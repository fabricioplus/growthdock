use crate::logger;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeatherSnapshot {
    pub location_name: String,
    pub query: String,
    pub latitude: f64,
    pub longitude: f64,
    pub temp_c: f64,
    pub feels_like_c: f64,
    pub temp_min_c: Option<f64>,
    pub temp_max_c: Option<f64>,
    pub humidity_pct: u32,
    pub wind_kmh: f64,
    pub precip_prob_pct: Option<u32>,
    pub condition_code: String,
    pub condition_label: String,
    pub is_day: bool,
    pub unit: String,
    pub provider: String,
    pub updated_at: String,
}

#[derive(Debug, Clone)]
struct GeoResult {
    name: String,
    latitude: f64,
    longitude: f64,
}

static GEO_CACHE: OnceLock<Mutex<HashMap<String, GeoResult>>> = OnceLock::new();
type WeatherCache = HashMap<String, (DateTime<Utc>, WeatherSnapshot)>;
static WEATHER_CACHE: OnceLock<Mutex<WeatherCache>> = OnceLock::new();

fn url_encode_query(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for b in input.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            b' ' => out.push_str("%20"),
            other => {
                out.push_str(&format!("%{:02X}", other));
            }
        }
    }
    out
}

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Cliente HTTPS nativo usando WinHTTP de Windows (cero crates externos, cero consola, sin CORS).
#[cfg(windows)]
fn https_request(
    method: &str,
    host: &str,
    path_and_query: &str,
    extra_headers: &[(&str, &str)],
    body: Option<&[u8]>,
) -> Result<(u32, String), String> {
    use std::ffi::c_void;

    type HInternet = *mut c_void;

    const WINHTTP_ACCESS_TYPE_DEFAULT_PROXY: u32 = 0;
    const WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY: u32 = 4;
    const WINHTTP_FLAG_SECURE: u32 = 0x0080_0000;
    const WINHTTP_ADDREQ_FLAG_ADD: u32 = 0x2000_0000;
    const WINHTTP_ADDREQ_FLAG_REPLACE: u32 = 0x8000_0000;
    const WINHTTP_QUERY_STATUS_CODE: u32 = 19;
    const WINHTTP_QUERY_FLAG_NUMBER: u32 = 0x2000_0000;

    #[link(name = "winhttp")]
    extern "system" {
        fn WinHttpOpen(
            agent: *const u16,
            access_type: u32,
            proxy: *const u16,
            proxy_bypass: *const u16,
            flags: u32,
        ) -> HInternet;
        fn WinHttpSetTimeouts(
            handle: HInternet,
            resolve_timeout: i32,
            connect_timeout: i32,
            send_timeout: i32,
            receive_timeout: i32,
        ) -> i32;
        fn WinHttpConnect(
            session: HInternet,
            server_name: *const u16,
            server_port: u16,
            reserved: u32,
        ) -> HInternet;
        fn WinHttpOpenRequest(
            connect: HInternet,
            verb: *const u16,
            object_name: *const u16,
            version: *const u16,
            referrer: *const u16,
            accept_types: *const *const u16,
            flags: u32,
        ) -> HInternet;
        fn WinHttpAddRequestHeaders(
            request: HInternet,
            headers: *const u16,
            headers_length: u32,
            modifiers: u32,
        ) -> i32;
        fn WinHttpSendRequest(
            request: HInternet,
            headers: *const u16,
            headers_length: u32,
            optional: *const c_void,
            optional_length: u32,
            total_length: u32,
            context: usize,
        ) -> i32;
        fn WinHttpReceiveResponse(request: HInternet, reserved: *mut c_void) -> i32;
        fn WinHttpQueryHeaders(
            request: HInternet,
            info_level: u32,
            name: *const u16,
            buffer: *mut c_void,
            buffer_length: *mut u32,
            index: *mut u32,
        ) -> i32;
        fn WinHttpQueryDataAvailable(request: HInternet, bytes_available: *mut u32) -> i32;
        fn WinHttpReadData(
            request: HInternet,
            buffer: *mut c_void,
            bytes_to_read: u32,
            bytes_read: *mut u32,
        ) -> i32;
        fn WinHttpCloseHandle(handle: HInternet) -> i32;
    }

    struct HandleGuard(HInternet);
    impl Drop for HandleGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    WinHttpCloseHandle(self.0);
                }
            }
        }
    }

    let agent_w = to_wide_null("GrowthDock/0.1.0 (Windows; WeatherDocklet)");
    let host_w = to_wide_null(host);
    let verb_w = to_wide_null(method);
    let path_w = to_wide_null(path_and_query);

    unsafe {
        let mut session = WinHttpOpen(
            agent_w.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            std::ptr::null(),
            std::ptr::null(),
            0,
        );
        if session.is_null() {
            session = WinHttpOpen(
                agent_w.as_ptr(),
                WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
                std::ptr::null(),
                std::ptr::null(),
                0,
            );
        }
        if session.is_null() {
            return Err("No se pudo inicializar WinHTTP".to_string());
        }
        let _session_guard = HandleGuard(session);
        WinHttpSetTimeouts(session, 5000, 5000, 6000, 8000);

        let connect = WinHttpConnect(session, host_w.as_ptr(), 443, 0);
        if connect.is_null() {
            return Err(format!("No se pudo conectar con {host}"));
        }
        let _connect_guard = HandleGuard(connect);

        let request = WinHttpOpenRequest(
            connect,
            verb_w.as_ptr(),
            path_w.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if request.is_null() {
            return Err(format!("No se pudo abrir solicitud HTTPS a {host}"));
        }
        let _request_guard = HandleGuard(request);

        for (k, v) in extra_headers {
            let hdr_w = to_wide_null(&format!("{k}: {v}\r\n"));
            WinHttpAddRequestHeaders(
                request,
                hdr_w.as_ptr(),
                u32::MAX,
                WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE,
            );
        }

        let (opt_ptr, opt_len) = match body {
            Some(bytes) if !bytes.is_empty() => {
                (bytes.as_ptr() as *const c_void, bytes.len() as u32)
            }
            _ => (std::ptr::null(), 0),
        };

        if WinHttpSendRequest(request, std::ptr::null(), 0, opt_ptr, opt_len, opt_len, 0) == 0 {
            return Err(format!("Error enviando solicitud a {host}"));
        }

        if WinHttpReceiveResponse(request, std::ptr::null_mut()) == 0 {
            return Err(format!("Sin respuesta de {host}"));
        }

        let mut status_code: u32 = 0;
        let mut status_size: u32 = std::mem::size_of::<u32>() as u32;
        WinHttpQueryHeaders(
            request,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            std::ptr::null(),
            &mut status_code as *mut u32 as *mut c_void,
            &mut status_size,
            std::ptr::null_mut(),
        );

        let mut resp_bytes: Vec<u8> = Vec::with_capacity(4096);
        loop {
            let mut avail: u32 = 0;
            if WinHttpQueryDataAvailable(request, &mut avail) == 0 || avail == 0 {
                break;
            }
            let chunk_size = avail.min(32768) as usize;
            let mut buf = vec![0u8; chunk_size];
            let mut read: u32 = 0;
            if WinHttpReadData(
                request,
                buf.as_mut_ptr() as *mut c_void,
                chunk_size as u32,
                &mut read,
            ) == 0
                || read == 0
            {
                break;
            }
            resp_bytes.extend_from_slice(&buf[..read as usize]);
            if resp_bytes.len() > 512 * 1024 {
                break;
            }
        }

        Ok((
            status_code,
            String::from_utf8_lossy(&resp_bytes).to_string(),
        ))
    }
}

#[cfg(not(windows))]
fn https_request(
    _method: &str,
    _host: &str,
    _path_and_query: &str,
    _extra_headers: &[(&str, &str)],
    _body: Option<&[u8]>,
) -> Result<(u32, String), String> {
    Err("Solo compatible en Windows".to_string())
}

fn looks_like_postal_or_compound(q: &str) -> bool {
    let trimmed = q.trim();
    trimmed.contains(',') || trimmed.chars().any(|c| c.is_ascii_digit())
}

fn geocode_nominatim(query: &str) -> Result<GeoResult, String> {
    let encoded = url_encode_query(query);
    let path =
        format!("/search?q={encoded}&format=json&addressdetails=1&limit=3&accept-language=es");
    let (status, body) = https_request(
        "GET",
        "nominatim.openstreetmap.org",
        &path,
        &[("Accept", "application/json")],
        None,
    )?;
    if !(200..300).contains(&status) {
        return Err(format!("Nominatim respondió HTTP {status}"));
    }

    let arr = serde_json::from_str::<serde_json::Value>(&body)
        .map_err(|_| "Respuesta inválida de geocodificación".to_string())?;
    let first = arr
        .as_array()
        .and_then(|a| a.first())
        .ok_or_else(|| format!("No se encontró la ubicación \"{query}\""))?;

    let lat = first
        .get("lat")
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse::<f64>().ok())
        .ok_or_else(|| "Latitud no válida".to_string())?;
    let lon = first
        .get("lon")
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse::<f64>().ok())
        .ok_or_else(|| "Longitud no válida".to_string())?;

    let addr = first.get("address");
    let city = addr
        .and_then(|a| {
            a.get("city")
                .or_else(|| a.get("town"))
                .or_else(|| a.get("municipality"))
                .or_else(|| a.get("suburb"))
                .or_else(|| a.get("village"))
                .or_else(|| a.get("state"))
        })
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let country = addr
        .and_then(|a| a.get("country"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let display_name = match (city, country) {
        (Some(c), Some(co)) => format!("{c}, {co}"),
        (Some(c), None) => c,
        _ => first
            .get("display_name")
            .and_then(|v| v.as_str())
            .map(|s| {
                s.split(',')
                    .take(2)
                    .map(str::trim)
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| query.to_string()),
    };

    Ok(GeoResult {
        name: display_name,
        latitude: lat,
        longitude: lon,
    })
}

fn geocode_open_meteo(query: &str) -> Result<GeoResult, String> {
    let encoded = url_encode_query(query);
    let path = format!("/v1/search?name={encoded}&count=3&language=es&format=json");
    let (status, body) = https_request(
        "GET",
        "geocoding-api.open-meteo.com",
        &path,
        &[("Accept", "application/json")],
        None,
    )?;
    if !(200..300).contains(&status) {
        return Err(format!("Geocoding respondió HTTP {status}"));
    }

    let val = serde_json::from_str::<serde_json::Value>(&body)
        .map_err(|_| "Respuesta JSON inválida de Open-Meteo Geocoding".to_string())?;
    let first = val
        .get("results")
        .and_then(|r| r.as_array())
        .and_then(|a| a.first())
        .ok_or_else(|| format!("No se encontró \"{query}\""))?;

    let lat = first
        .get("latitude")
        .and_then(|v| v.as_f64())
        .ok_or_else(|| "Latitud no válida".to_string())?;
    let lon = first
        .get("longitude")
        .and_then(|v| v.as_f64())
        .ok_or_else(|| "Longitud no válida".to_string())?;

    let place = first
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or(query)
        .trim();
    let country = first
        .get("country")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let display_name = match country {
        Some(co) if !place.eq_ignore_ascii_case(co) => format!("{place}, {co}"),
        _ => place.to_string(),
    };

    Ok(GeoResult {
        name: display_name,
        latitude: lat,
        longitude: lon,
    })
}

fn resolve_location(query: &str) -> Result<GeoResult, String> {
    let clean = query.trim();
    if clean.is_empty() {
        return Err("Ingresa un código postal o nombre de ciudad".to_string());
    }
    let key = clean.to_ascii_lowercase();
    let cache = GEO_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock() {
        if let Some(found) = guard.get(&key) {
            return Ok(found.clone());
        }
    }

    // Si parece código postal o incluye país ("Lima, Peru" / "15074"), priorizar Nominatim
    // y usar Open-Meteo como respaldo (o viceversa para ciudades simples).
    let res = if looks_like_postal_or_compound(clean) {
        geocode_nominatim(clean).or_else(|_| geocode_open_meteo(clean))
    } else {
        geocode_open_meteo(clean).or_else(|_| geocode_nominatim(clean))
    }?;

    if let Ok(mut guard) = cache.lock() {
        guard.insert(key, res.clone());
    }
    Ok(res)
}

fn map_wmo_code(code: i64) -> (&'static str, &'static str) {
    match code {
        0 => ("clear", "Despejado"),
        1 => ("clear", "Mayormente despejado"),
        2 => ("partly-cloudy", "Parcialmente nublado"),
        3 => ("cloudy", "Nublado"),
        45 | 48 => ("fog", "Niebla"),
        51 | 53 | 55 | 56 | 57 => ("drizzle", "Llovizna"),
        61 | 63 => ("rain", "Lluvia"),
        65..=67 => ("rain", "Lluvia intensa"),
        71 | 73 | 75 | 77 | 85 | 86 => ("snow", "Nieve"),
        80..=82 => ("rain", "Chubascos"),
        95 | 96 | 99 => ("storm", "Tormenta eléctrica"),
        _ => ("partly-cloudy", "Variable"),
    }
}

fn map_meteum_condition(raw: &str) -> (&'static str, &'static str) {
    match raw.trim().to_ascii_uppercase().as_str() {
        "CLEAR" => ("clear", "Despejado"),
        "PARTLY_CLOUDY" => ("partly-cloudy", "Parcialmente nublado"),
        "CLOUDY" => ("cloudy", "Nublado"),
        "OVERCAST" => ("cloudy", "Muy nublado"),
        "LIGHT_RAIN" | "DRIZZLE" => ("drizzle", "Llovizna"),
        "RAIN" | "MODERATE_RAIN" => ("rain", "Lluvia"),
        "HEAVY_RAIN" | "CONTINUOUS_HEAVY_RAIN" | "SHOWERS" => ("rain", "Lluvia intensa"),
        "WET_SNOW" | "LIGHT_SNOW" | "SNOW" | "SNOW_SHOWERS" | "HAIL" => ("snow", "Nieve"),
        "THUNDERSTORM" | "THUNDERSTORM_WITH_RAIN" | "THUNDERSTORM_WITH_HAIL" => {
            ("storm", "Tormenta eléctrica")
        }
        _ => ("partly-cloudy", "Variable"),
    }
}

/// Consulta oficial a Meteum AI GraphQL cuando el usuario ingresa su API Key de meteum.ai.
fn fetch_meteum_ai(
    geo: &GeoResult,
    raw_query: &str,
    unit: &str,
    api_key: &str,
) -> Result<WeatherSnapshot, String> {
    let gql_query = format!(
        "{{ weatherByPoint(request: {{ lat: {:.5}, lon: {:.5} }}) {{ now {{ temperature feelsLike humidity windSpeed condition daytime }} forecast {{ days(limit: 1) {{ parts {{ dayShort {{ temperatureMax temperatureMin }} }} }} }} }} }}",
        geo.latitude, geo.longitude
    );
    let payload = serde_json::json!({ "query": gql_query }).to_string();

    let (status, body) = https_request(
        "POST",
        "api.weather.yandex.ru",
        "/graphql/query",
        &[
            ("Content-Type", "application/json"),
            ("Accept", "application/json"),
            ("X-Yandex-Weather-Key", api_key.trim()),
            ("X-Meteum-API-Key", api_key.trim()),
        ],
        Some(payload.as_bytes()),
    )?;

    if !(200..300).contains(&status) {
        return Err(format!("Meteum AI respondió HTTP {status}"));
    }

    let val = serde_json::from_str::<serde_json::Value>(&body)
        .map_err(|_| "Respuesta JSON inválida de Meteum AI".to_string())?;
    let point = val
        .get("data")
        .and_then(|d| d.get("weatherByPoint"))
        .ok_or_else(|| "Meteum AI no devolvió weatherByPoint (revisa tu API Key)".to_string())?;
    let now = point
        .get("now")
        .ok_or_else(|| "Meteum AI no devolvió datos actuales".to_string())?;

    let temp_c = now
        .get("temperature")
        .and_then(|v| v.as_f64())
        .ok_or_else(|| "Temperatura no disponible en Meteum AI".to_string())?;
    let feels_like_c = now
        .get("feelsLike")
        .and_then(|v| v.as_f64())
        .unwrap_or(temp_c);
    let humidity_pct = now
        .get("humidity")
        .and_then(|v| v.as_f64())
        .map(|v| v.round().clamp(0.0, 100.0) as u32)
        .unwrap_or(0);
    // Meteum devuelve velocidad de viento en m/s -> convertir a km/h
    let wind_kmh = now
        .get("windSpeed")
        .and_then(|v| v.as_f64())
        .map(|ms| (ms * 3.6 * 10.0).round() / 10.0)
        .unwrap_or(0.0);
    let cond_raw = now
        .get("condition")
        .and_then(|v| v.as_str())
        .unwrap_or("PARTLY_CLOUDY");
    let (condition_code, condition_label) = map_meteum_condition(cond_raw);
    let is_day = now
        .get("daytime")
        .and_then(|v| v.as_str())
        .map(|s| !s.eq_ignore_ascii_case("NIGHT"))
        .unwrap_or(true);

    let day_short = point
        .get("forecast")
        .and_then(|f| f.get("days"))
        .and_then(|d| d.as_array())
        .and_then(|a| a.first())
        .and_then(|d| d.get("parts"))
        .and_then(|p| p.get("dayShort"));
    let temp_max_c = day_short
        .and_then(|d| d.get("temperatureMax"))
        .and_then(|v| v.as_f64());
    let temp_min_c = day_short
        .and_then(|d| d.get("temperatureMin"))
        .and_then(|v| v.as_f64());

    Ok(WeatherSnapshot {
        location_name: geo.name.clone(),
        query: raw_query.to_string(),
        latitude: geo.latitude,
        longitude: geo.longitude,
        temp_c,
        feels_like_c,
        temp_min_c,
        temp_max_c,
        humidity_pct,
        wind_kmh,
        precip_prob_pct: None,
        condition_code: condition_code.to_string(),
        condition_label: condition_label.to_string(),
        is_day,
        unit: unit.to_string(),
        provider: "Meteum AI".to_string(),
        updated_at: Utc::now().to_rfc3339(),
    })
}

fn fetch_open_meteo(
    geo: &GeoResult,
    raw_query: &str,
    unit: &str,
) -> Result<WeatherSnapshot, String> {
    let path = format!(
        "/v1/forecast?latitude={:.5}&longitude={:.5}&current=temperature_2m,relative_humidity_2m,apparent_temperature,is_day,weather_code,wind_speed_10m&daily=temperature_2m_max,temperature_2m_min,precipitation_probability_max&forecast_days=1&timezone=auto",
        geo.latitude, geo.longitude
    );
    let (status, body) = https_request(
        "GET",
        "api.open-meteo.com",
        &path,
        &[("Accept", "application/json")],
        None,
    )?;
    if !(200..300).contains(&status) {
        return Err(format!("Open-Meteo respondió HTTP {status}"));
    }

    let val = serde_json::from_str::<serde_json::Value>(&body)
        .map_err(|_| "Respuesta JSON inválida de Open-Meteo".to_string())?;
    let cur = val
        .get("current")
        .ok_or_else(|| "Datos de clima actual no disponibles".to_string())?;

    let temp_c = cur
        .get("temperature_2m")
        .and_then(|v| v.as_f64())
        .ok_or_else(|| "Temperatura no disponible".to_string())?;
    let feels_like_c = cur
        .get("apparent_temperature")
        .and_then(|v| v.as_f64())
        .unwrap_or(temp_c);
    let humidity_pct = cur
        .get("relative_humidity_2m")
        .and_then(|v| v.as_f64())
        .map(|v| v.round().clamp(0.0, 100.0) as u32)
        .unwrap_or(0);
    let wind_kmh = cur
        .get("wind_speed_10m")
        .and_then(|v| v.as_f64())
        .map(|v| (v * 10.0).round() / 10.0)
        .unwrap_or(0.0);
    let is_day = cur.get("is_day").and_then(|v| v.as_i64()).unwrap_or(1) != 0;
    let wmo = cur
        .get("weather_code")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    let (condition_code, condition_label) = map_wmo_code(wmo);

    let daily = val.get("daily");
    let temp_max_c = daily
        .and_then(|d| d.get("temperature_2m_max"))
        .and_then(|a| a.as_array())
        .and_then(|a| a.first())
        .and_then(|v| v.as_f64());
    let temp_min_c = daily
        .and_then(|d| d.get("temperature_2m_min"))
        .and_then(|a| a.as_array())
        .and_then(|a| a.first())
        .and_then(|v| v.as_f64());
    let precip_prob_pct = daily
        .and_then(|d| d.get("precipitation_probability_max"))
        .and_then(|a| a.as_array())
        .and_then(|a| a.first())
        .and_then(|v| v.as_f64())
        .map(|v| v.round().clamp(0.0, 100.0) as u32);

    Ok(WeatherSnapshot {
        location_name: geo.name.clone(),
        query: raw_query.to_string(),
        latitude: geo.latitude,
        longitude: geo.longitude,
        temp_c,
        feels_like_c,
        temp_min_c,
        temp_max_c,
        humidity_pct,
        wind_kmh,
        precip_prob_pct,
        condition_code: condition_code.to_string(),
        condition_label: condition_label.to_string(),
        is_day,
        unit: unit.to_string(),
        provider: "Open-Meteo".to_string(),
        updated_at: Utc::now().to_rfc3339(),
    })
}

pub fn get_weather(
    location_query: &str,
    unit: &str,
    meteum_api_key: &str,
    force_refresh: bool,
) -> Result<WeatherSnapshot, String> {
    let clean_query = location_query.trim();
    if clean_query.is_empty() {
        return Err("Configura un código postal o lugar en Ajustes".to_string());
    }
    let norm_unit = if unit.trim().eq_ignore_ascii_case("F") {
        "F"
    } else {
        "C"
    };
    let clean_key = meteum_api_key.trim();
    let cache_key = format!(
        "{}|{}|{}",
        clean_query.to_ascii_lowercase(),
        norm_unit,
        if clean_key.is_empty() {
            "free"
        } else {
            "meteum"
        }
    );

    let cache = WEATHER_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let now = Utc::now();
    let mut stale_fallback: Option<WeatherSnapshot> = None;

    if let Ok(guard) = cache.lock() {
        if let Some((ts, snap)) = guard.get(&cache_key) {
            if !force_refresh && (now - *ts) < Duration::minutes(15) {
                return Ok(snap.clone());
            }
            stale_fallback = Some(snap.clone());
        }
    }

    let geo = match resolve_location(clean_query) {
        Ok(g) => g,
        Err(err) => {
            if let Some(prev) = stale_fallback {
                return Ok(prev);
            }
            return Err(err);
        }
    };

    let result = if !clean_key.is_empty() {
        match fetch_meteum_ai(&geo, clean_query, norm_unit, clean_key) {
            Ok(snap) => Ok(snap),
            Err(err) => {
                logger::warn(
                    "weather",
                    format!(
                        "Meteum AI no respondió ({err}); usando respaldo automático Open-Meteo"
                    ),
                );
                fetch_open_meteo(&geo, clean_query, norm_unit)
            }
        }
    } else {
        fetch_open_meteo(&geo, clean_query, norm_unit)
    };

    match result {
        Ok(snap) => {
            if let Ok(mut guard) = cache.lock() {
                guard.insert(cache_key, (Utc::now(), snap.clone()));
            }
            Ok(snap)
        }
        Err(err) => {
            if let Some(prev) = stale_fallback {
                Ok(prev)
            } else {
                Err(err)
            }
        }
    }
}
