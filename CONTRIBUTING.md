# Contribuir a GrowthDock

[README](README.md) · [Guía de uso](docs/guia.md) · [Incidencias](https://github.com/fabricioplus/growthdock/issues)

Para informar de un fallo, indica la versión de Windows, la de GrowthDock, los pasos para reproducirlo y el resultado esperado. Si afecta a un grupo de ventanas, incluye la aplicación y cuántas sesiones tenías abiertas. Evita compartir registros completos, claves o rutas personales.

Para proponer un cambio, crea una rama en tu copia del repositorio. Incluye una prueba que cubra el comportamiento nuevo o una captura con datos de ejemplo si el cambio es visual. Describe en la solicitud de incorporación qué comprobaste en Windows.

## Primeros pasos

Para compilar en Windows x64 necesitas Microsoft Edge WebView2 Runtime, Rust 1.100 o posterior con la cadena de herramientas MSVC y Visual Studio Build Tools con la carga de trabajo **Desarrollo para el escritorio con C++** y un SDK de Windows. El monitor de IA usa `CommandExt::show_window` para las consultas en segundo plano.

```powershell
git clone https://github.com/fabricioplus/growthdock.git
cd growthdock
cargo run --locked --bin growthdock
```

Si ya tienes una versión abierta, sal desde el icono de GrowthDock en la bandeja antes de iniciar otra. La aplicación solo permite una instancia por sesión de Windows.

Para compilar el ejecutable optimizado, ejecuta `cargo build --release --locked --bin growthdock`. El resultado queda en `target/release/growthdock.exe`.

### Generar el instalador

Para generar el instalador NSIS, instala la CLI de Tauri 2 y ejecuta la compilación desde la raíz del repositorio.

```powershell
cargo install tauri-cli --version "^2" --locked
cargo tauri build --bundles nsis
```

El instalador se guarda en `target/release/bundle/nsis/`.

### Vista previa con datos simulados

Si tienes Python 3, puedes explorar la interfaz sin iniciar la aplicación de escritorio.

```powershell
python -m http.server 8080 --bind 127.0.0.1 --directory ui
```

Abre el [dock](http://127.0.0.1:8080/index.html) o el [monitor de IA](http://127.0.0.1:8080/ai-monitor.html). En este modo las acciones sobre Windows y las integraciones con las herramientas de IA se simulan. Los ajustes de prueba se guardan en el navegador. Pulsa `Ctrl+C` en la terminal para detener el servidor.

Con Playwright para Python y Chromium instalados, ejecuta `python tests/iconos.py` para verificar el encabezado de las sesiones, el bloqueo y la reorganización de iconos en los cuatro bordes. Usa `python tests/arranque.py` para comprobar el arranque y la salida si fallan los iconos o algún módulo. Ambas pruebas funcionan con datos simulados sin iniciar GrowthDock.

## Estructura del código

| Ruta | Responsabilidad |
| --- | --- |
| `Cargo.toml` y `Cargo.lock` | Espacio de trabajo, perfil de compilación y dependencias fijadas |
| `src-tauri/tauri.conf.json` y `src-tauri/capabilities/` | Ventanas, permisos, política de contenido y empaquetado |
| `src-tauri/src/main.rs` y `lib.rs` | Inicio, instancia única, comunicación con la interfaz y ciclo de vida |
| `config.rs` y `logger.rs` | Persistencia y diagnósticos |
| `windows_tracker.rs`, `cursor_passthrough.rs`, `shortcuts.rs`, `mouse.rs`, `desktop.rs`, `taskbar.rs` y `system_tray.rs` | Ventanas, interacción con el escritorio, barra de tareas y bandeja |
| `installed_apps.rs`, `icons.rs` e `icon_packs.rs` | Detección de aplicaciones, accesos directos y caché de iconos |
| `ai_monitor.rs`, `dev_ports.rs`, `port_groups.rs`, `power.rs` y `weather.rs` | Uso de IA, puertos, energía y clima |
| `ui/` | Dos páginas HTML, estilos y módulos JavaScript. `js/bridge.js` conecta la interfaz con Tauri o con los datos simulados |
| `docs/` | Página informativa, capturas en modo de demostración y guía de uso |
| `tests/ui.test.mjs` | Pruebas de la interfaz y de la comunicación con Rust |

Los archivos Rust de la tabla se encuentran en `src-tauri/src/`.

## Comprobaciones de desarrollo

Usa Rust estable con Rustfmt y Clippy. Para las pruebas de la interfaz se recomienda Node.js 22.19 o posterior. No se necesita instalar paquetes de npm.

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
node --test tests/ui.test.mjs
```

El [flujo de GitHub Actions](.github/workflows/windows.yml) ejecuta estas comprobaciones, revisa la sintaxis de JavaScript y compila el binario en Windows en cada envío de cambios y solicitud de incorporación.

Para comprobar cambios en la página informativa, abre `docs/index.html` desde el navegador. El sitio usa archivos estáticos sin dependencias de compilación.
