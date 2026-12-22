//! La entrada del botón principal y los atajos de ratón se activan por separado.
use crate::config::OutsideClickMode;
use crate::shortcuts::MouseTrigger;
use std::time::{Duration, Instant};
use tauri::WebviewWindow;

const BUTTONS: [MouseTrigger; 6] = [
    MouseTrigger::Middle,
    MouseTrigger::Back,
    MouseTrigger::Forward,
    MouseTrigger::Button6,
    MouseTrigger::Button7,
    MouseTrigger::Button8,
];

const OUTSIDE_CLICK_INTERVAL: Duration = Duration::from_secs(1);

/// Solo se arma tras ver el botón suelto. Una pulsación que comenzó antes de
/// mostrar el dock o durante un menú nunca cuenta como clic exterior.
#[derive(Default)]
struct OutsideClicks {
    ready: bool,
    pressed_at: Option<(i32, i32)>,
    first: Option<Instant>,
}

#[derive(Default)]
pub struct ClickInput {
    gesture: OutsideClicks,
    active: bool,
    #[cfg(windows)]
    device: Option<win::MouseDevice>,
}

impl ClickInput {
    fn eligible_point(
        &mut self,
        mode: OutsideClickMode,
        point: Option<(i32, i32)>,
    ) -> Option<(i32, i32)> {
        let point = point.filter(|_| mode != OutsideClickMode::Classic);
        if self.active && point.is_none() {
            *self = Self::default();
        }
        point
    }

    #[cfg(windows)]
    pub fn event_handle(&self) -> Option<windows_sys::Win32::Foundation::HANDLE> {
        self.device.as_ref()?.event_handle()
    }

    pub fn sample(
        &mut self,
        window: &WebviewWindow,
        now: Instant,
        mode: OutsideClickMode,
        point: Option<(i32, i32)>,
        outside: bool,
    ) -> bool {
        let Some(point) = self.eligible_point(mode, point) else {
            return false;
        };
        #[cfg(windows)]
        {
            if !self.active {
                self.active = true;
                self.device = win::MouseDevice::open(window, true);
                self.gesture.ready = self.device.is_some();
                if self.device.is_none() {
                    crate::logger::warn("diagnostic", "Clic exterior con lectura de reserva");
                }
            }
            let gesture = &mut self.gesture;
            let mut feed = |time, down| {
                let external =
                    outside && !(down && gesture.ready && win::other_panel_at(window, point));
                gesture.update(time, mode, point, external, down)
            };
            if let Some(device) = &self.device {
                if let Some(dismiss) = device.read_clicks(now, &mut feed) {
                    // Si el botón continúa pulsado, comprobar también el recorrido del arrastre.
                    return dismiss
                        || (gesture.pressed_at.is_some()
                            && gesture.update(now, mode, point, outside, true));
                }
                self.device = None;
                self.gesture = OutsideClicks::default();
                return false;
            }
            feed(now, win::primary_down())
        }
        #[cfg(not(windows))]
        {
            let _ = (window, now, outside, point);
            false
        }
    }
}

impl OutsideClicks {
    fn update(
        &mut self,
        now: Instant,
        mode: OutsideClickMode,
        point: (i32, i32),
        outside: bool,
        down: bool,
    ) -> bool {
        if down && self.ready {
            self.ready = false;
            self.pressed_at = Some(point);
        }
        if !down {
            self.ready = true;
        }
        let Some((x, y)) = self.pressed_at else {
            return false;
        };
        // Cancelar en cuanto el puntero arrastra, incluso si vuelve al origen.
        if !outside || point.0.abs_diff(x) > 4 || point.1.abs_diff(y) > 4 {
            self.pressed_at = None;
            self.first = None;
            return false;
        }
        if down {
            return false;
        }
        self.pressed_at = None;
        if mode == OutsideClickMode::Immediate
            || self
                .first
                .is_some_and(|t| now.duration_since(t) <= OUTSIDE_CLICK_INTERVAL)
        {
            self.first = None;
            return true;
        }
        self.first = Some(now);
        false
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Capture {
    pub id: u32,
    expires: Instant,
}

impl Capture {
    pub fn new(id: u32) -> Self {
        Self {
            id,
            expires: Instant::now() + Duration::from_secs(12),
        }
    }

    pub fn active(self) -> bool {
        Instant::now() < self.expires
    }
}

#[derive(Default)]
pub struct Sampler {
    previous: u8,
    capturing: Option<u32>,
    #[cfg(windows)]
    device: Option<win::MouseDevice>,
    #[cfg(windows)]
    retry: Option<Instant>,
}

impl Sampler {
    pub fn sample(
        &mut self,
        window: &WebviewWindow,
        assigned: MouseTrigger,
        capture: Option<Capture>,
    ) -> (bool, Option<(u32, MouseTrigger)>) {
        #[cfg(windows)]
        let down = {
            let mut buttons = win::standard_buttons(assigned, capture.is_some());
            if capture.is_some()
                || matches!(
                    assigned,
                    MouseTrigger::Button6 | MouseTrigger::Button7 | MouseTrigger::Button8
                )
            {
                if self.device.is_none() && self.retry.is_none_or(|after| Instant::now() >= after) {
                    self.device = win::MouseDevice::open(window, false);
                    self.retry = Some(Instant::now() + Duration::from_secs(2));
                }
                if let Some(device) = self.device.as_ref() {
                    match device.buttons() {
                        Some(pressed) => buttons |= pressed,
                        None => {
                            self.device = None;
                            self.retry = Some(Instant::now() + Duration::from_secs(2));
                        }
                    }
                }
            } else {
                self.device = None;
                self.retry = None;
            }
            buttons
        };
        #[cfg(not(windows))]
        let down = {
            let _ = window;
            0
        };
        self.transition(assigned, capture.map(|c| c.id), down)
    }

    fn transition(
        &mut self,
        assigned: MouseTrigger,
        capture: Option<u32>,
        down: u8,
    ) -> (bool, Option<(u32, MouseTrigger)>) {
        let fresh = down & !self.previous;
        self.previous = down;
        if self.capturing != capture {
            self.capturing = capture;
            // Ignorar el botón que ya estaba pulsado al iniciar o cancelar.
            return (false, None);
        }
        if fresh == 0 {
            return (false, None);
        }
        if let Some(id) = capture {
            let button = BUTTONS
                .iter()
                .enumerate()
                .find(|(i, _)| fresh & (1 << i) != 0)
                .map(|(_, &button)| (id, button));
            return (false, button);
        }
        (
            BUTTONS
                .iter()
                .enumerate()
                .any(|(i, &b)| assigned == b && fresh & (1 << i) != 0),
            None,
        )
    }
}

#[cfg(any(windows, test))]
fn extended_bits(raw: [u8; 8]) -> u8 {
    // DIMOUSESTATE2 numera desde cero. Los primeros cinco ya los gestiona Win32.
    (5..8).fold(0, |bits, i| bits | ((raw[i] >> 7) << (i - 2)))
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use windows::{
        core::Interface,
        Win32::{
            Devices::HumanInterfaceDevice::{
                DirectInput8Create, GUID_SysMouse, IDirectInput8W, IDirectInputDevice8W,
                DIDATAFORMAT, DIDEVICEOBJECTDATA, DIDFT_ANYINSTANCE, DIDFT_BUTTON, DIDF_RELAXIS,
                DIMOUSESTATE2, DIOBJECTDATAFORMAT, DIPH_DEVICE, DIPROPDWORD, DIPROPHEADER,
                DIRECTINPUT_VERSION, DISCL_BACKGROUND, DISCL_NONEXCLUSIVE,
            },
            Foundation::HWND,
            System::LibraryLoader::GetModuleHandleW,
        },
    };

    // El descriptor de dinput8.lib referencia los identificadores de dxguid.lib.
    #[link(name = "dxguid", kind = "static", modifiers = "-bundle")]
    extern "C" {}

    #[link(name = "dinput8", kind = "static", modifiers = "-bundle")]
    extern "C" {
        static c_dfDIMouse2: DIDATAFORMAT;
    }

    fn primary_index() -> u32 {
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_SWAPBUTTON};
        u32::from(unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0)
    }

    pub fn primary_down() -> bool {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
            GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON,
        };
        unsafe {
            let button = if primary_index() != 0 {
                VK_RBUTTON
            } else {
                VK_LBUTTON
            };
            GetAsyncKeyState(i32::from(button)) < 0
        }
    }

    pub fn other_panel_at(window: &WebviewWindow, (x, y): (i32, i32)) -> bool {
        use windows_sys::Win32::Foundation::POINT;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetAncestor, GetWindowThreadProcessId, WindowFromPoint, GA_ROOT,
        };
        unsafe {
            let mut pid = 0;
            let root = GetAncestor(WindowFromPoint(POINT { x, y }), GA_ROOT);
            GetWindowThreadProcessId(root, &mut pid);
            // El HWND transparente del propio dock puede cubrir toda la pantalla.
            // Su zona de interacción ya se comprobó en el controlador de visibilidad.
            pid == std::process::id() && window.hwnd().is_ok_and(|dock| dock.0 != root)
        }
    }

    pub fn standard_buttons(assigned: MouseTrigger, capture: bool) -> u8 {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
            GetAsyncKeyState, VK_MBUTTON, VK_XBUTTON1, VK_XBUTTON2,
        };
        let mut bits = 0;
        for (i, vk) in [VK_MBUTTON, VK_XBUTTON1, VK_XBUTTON2]
            .into_iter()
            .enumerate()
        {
            if (capture || assigned == BUTTONS[i]) && unsafe { GetAsyncKeyState(i32::from(vk)) } < 0
            {
                bits |= 1 << i;
            }
        }
        bits
    }

    pub struct MouseDevice {
        mouse: IDirectInputDevice8W,
        _input: IDirectInput8W,
        event: Option<OwnedHandle>,
    }

    impl MouseDevice {
        pub fn open(window: &WebviewWindow, primary_only: bool) -> Option<Self> {
            let hwnd = HWND(window.hwnd().ok()?.0);
            Self::open_hwnd(hwnd, primary_only)
        }

        fn open_hwnd(hwnd: HWND, primary_only: bool) -> Option<Self> {
            // Acceso compartido. No se bloquea la entrada para otras aplicaciones.
            unsafe {
                let mut ptr = std::ptr::null_mut();
                DirectInput8Create(
                    GetModuleHandleW(None).ok()?.into(),
                    DIRECTINPUT_VERSION,
                    &IDirectInput8W::IID,
                    &mut ptr,
                    None,
                )
                .ok()?;
                if ptr.is_null() {
                    return None;
                }
                let input = IDirectInput8W::from_raw(ptr);
                let mut device = None;
                input.CreateDevice(&GUID_SysMouse, &mut device, None).ok()?;
                let mouse = device?;
                if primary_only {
                    Self::configure_primary(&mouse)?;
                } else {
                    let mut format = c_dfDIMouse2;
                    mouse.SetDataFormat(&mut format).ok()?;
                }
                mouse
                    .SetCooperativeLevel(hwnd, DISCL_NONEXCLUSIVE | DISCL_BACKGROUND)
                    .ok()?;
                let mut device = Self {
                    mouse,
                    _input: input,
                    event: None,
                };
                if primary_only {
                    let handle = windows_sys::Win32::System::Threading::CreateEventW(
                        std::ptr::null(),
                        0,
                        0,
                        std::ptr::null(),
                    );
                    if !handle.is_null() {
                        let event = OwnedHandle::from_raw_handle(handle);
                        if device
                            .mouse
                            .SetEventNotification(windows::Win32::Foundation::HANDLE(handle))
                            .is_ok()
                        {
                            device.event = Some(event);
                        }
                    }
                }
                device.mouse.Acquire().ok()?;
                Some(device)
            }
        }

        // Los dos primeros botones siguen el orden de c_dfDIMouse2. Sin ejes
        // ni rueda, mover el ratón no genera registros de movimiento.
        fn configure_primary(mouse: &IDirectInputDevice8W) -> Option<()> {
            let mut buttons = [0, 1].map(|offset| DIOBJECTDATAFORMAT {
                dwOfs: offset,
                dwType: DIDFT_BUTTON | DIDFT_ANYINSTANCE,
                ..Default::default()
            });
            let mut format = DIDATAFORMAT {
                dwSize: size_of::<DIDATAFORMAT>() as u32,
                dwObjSize: size_of::<DIOBJECTDATAFORMAT>() as u32,
                dwFlags: DIDF_RELAXIS,
                dwDataSize: 4,
                dwNumObjs: buttons.len() as u32,
                rgodf: buttons.as_mut_ptr(),
            };
            let mut buffer = DIPROPDWORD {
                diph: DIPROPHEADER {
                    dwSize: size_of::<DIPROPDWORD>() as u32,
                    dwHeaderSize: size_of::<DIPROPHEADER>() as u32,
                    dwObj: 0,
                    dwHow: DIPH_DEVICE,
                },
                dwData: 16,
            };
            unsafe {
                mouse.SetDataFormat(&mut format).ok()?;
                // dinput.h define DIPROP_BUFFERSIZE como MAKEDIPROP(1).
                mouse
                    .SetProperty(std::ptr::without_provenance(1), &mut buffer.diph)
                    .ok()?;
            }
            Some(())
        }

        pub fn event_handle(&self) -> Option<windows_sys::Win32::Foundation::HANDLE> {
            self.event.as_ref().map(AsRawHandle::as_raw_handle)
        }

        pub fn read_clicks(
            &self,
            now: Instant,
            feed: impl FnMut(Instant, bool) -> bool,
        ) -> Option<bool> {
            let mut events = [DIDEVICEOBJECTDATA::default(); 16];
            let mut count = events.len() as u32;
            unsafe {
                self.mouse
                    .GetDeviceData(
                        size_of::<DIDEVICEOBJECTDATA>() as u32,
                        events.as_mut_ptr(),
                        &mut count,
                        0,
                    )
                    .ok()?;
            }
            if count == 0 {
                return Some(false);
            }
            let ticks = unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount() };
            Some(Self::dispatch(
                &events[..count as usize],
                primary_index(),
                now,
                ticks,
                feed,
            ))
        }

        fn dispatch(
            events: &[DIDEVICEOBJECTDATA],
            primary: u32,
            now: Instant,
            ticks: u32,
            mut feed: impl FnMut(Instant, bool) -> bool,
        ) -> bool {
            events
                .iter()
                .filter(|event| event.dwOfs == primary)
                .any(|event| {
                    let age = Duration::from_millis(ticks.wrapping_sub(event.dwTimeStamp) as u64);
                    feed(
                        now.checked_sub(age).unwrap_or(now),
                        event.dwData & 0x80 != 0,
                    )
                })
        }

        pub fn buttons(&self) -> Option<u8> {
            let mut data = DIMOUSESTATE2::default();
            unsafe {
                self.mouse
                    .GetDeviceState(
                        std::mem::size_of_val(&data) as u32,
                        (&mut data as *mut DIMOUSESTATE2).cast(),
                    )
                    .ok()?;
            }
            Some(extended_bits(data.rgbButtons))
        }
    }

    impl Drop for MouseDevice {
        fn drop(&mut self) {
            unsafe {
                let _ = self.mouse.Unacquire();
                if self.event.is_some() {
                    let _ = self
                        .mouse
                        .SetEventNotification(windows::Win32::Foundation::HANDLE::default());
                }
            }
        }
    }

    #[test]
    fn two_short_clicks_in_one_read_use_the_device_clock() {
        let now = Instant::now();
        for gap in [12u32, 1000, 1001] {
            let events = [(0, 128), (5, 0), (gap, 128), (gap + 5, 0)].map(|(stamp, data)| {
                DIDEVICEOBJECTDATA {
                    dwTimeStamp: stamp.wrapping_sub(7),
                    dwData: data,
                    ..Default::default()
                }
            });
            let mut clicks = OutsideClicks {
                ready: true,
                ..Default::default()
            };
            let dismissed = MouseDevice::dispatch(&events, 0, now, gap, |at, down| {
                clicks.update(at, OutsideClickMode::Smart, (0, 0), true, down)
            });
            assert_eq!(dismissed, gap <= 1000);
        }
    }

    #[test]
    fn immediate_counts_only_the_configured_primary_button() {
        for primary in [0, 1] {
            let mut clicks = OutsideClicks {
                ready: true,
                ..Default::default()
            };
            for index in [1 - primary, primary] {
                let events = [128, 0].map(|data| DIDEVICEOBJECTDATA {
                    dwOfs: index,
                    dwData: data,
                    ..Default::default()
                });
                let dismiss =
                    MouseDevice::dispatch(&events, primary, Instant::now(), 0, |at, down| {
                        clicks.update(at, OutsideClickMode::Immediate, (0, 0), true, down)
                    });
                assert_eq!(dismiss, index == primary);
            }
        }
    }

    #[test]
    #[ignore = "Requiere un escritorio de Windows con DirectInput"]
    fn primary_device_opens_and_signals_without_focus() {
        use std::ptr::null_mut;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            CreateWindowExW, DestroyWindow, WS_POPUP,
        };
        unsafe {
            let hwnd = CreateWindowExW(
                0,
                windows_sys::w!("STATIC"),
                std::ptr::null(),
                WS_POPUP,
                0,
                0,
                50,
                50,
                null_mut(),
                null_mut(),
                null_mut(),
                null_mut(),
            );
            assert!(!hwnd.is_null());
            let device = MouseDevice::open_hwnd(HWND(hwnd), true);
            let ready = device.as_ref().is_some_and(|d| {
                d.event_handle().is_some() && d.read_clicks(Instant::now(), |_, _| false).is_some()
            });
            drop(device);
            DestroyWindow(hwnd);
            assert!(
                ready,
                "DirectInput no pudo preparar la lectura del botón principal"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smart_clicks_allow_one_second_inclusive_and_restart_after_timeout() {
        let start = Instant::now();
        for gap in [100, 999, 1000, 1001, 2000] {
            let mut clicks = OutsideClicks::default();
            let mut sample = |ms, down, x| {
                clicks.update(
                    start + Duration::from_millis(ms),
                    OutsideClickMode::Smart,
                    (x, 300),
                    true,
                    down,
                )
            };
            assert!(!sample(0, false, 100));
            assert!(!sample(24, true, 100));
            assert!(!sample(48, false, 100));
            // Los dos clics pueden apuntar a lugares diferentes de la aplicación.
            assert!(!sample(24 + gap, true, 600));
            assert_eq!(sample(48 + gap, false, 600), gap <= 1000);
            assert!(!sample(72 + gap, true, 600));
            assert_eq!(sample(96 + gap, false, 600), gap > 1000);
        }
    }

    #[test]
    fn immediate_waits_for_release_and_ignores_holds_inside_clicks_and_drags() {
        let mut clicks = OutsideClicks::default();
        let mut sample = |x, outside, down| {
            clicks.update(
                Instant::now(),
                OutsideClickMode::Immediate,
                (x, 100),
                outside,
                down,
            )
        };
        assert!(!sample(100, true, true)); // botón ya pulsado al aparecer
        assert!(!sample(100, true, false));
        assert!(!sample(100, false, true));
        assert!(!sample(100, true, false));
        assert!(!sample(100, true, true));
        assert!(!sample(150, true, true));
        assert!(!sample(100, true, false));
        assert!(!sample(100, true, true));
        assert!(!sample(100, true, true));
        assert!(sample(101, true, false));
        assert!(!sample(101, true, false));
    }

    #[test]
    fn interactions_and_classic_mode_reset_pending_clicks() {
        use OutsideClickMode::*;
        let t = Instant::now();
        let p = (60, 90);
        for (mode, point) in [(Classic, Some(p)), (Smart, None)] {
            let mut input = ClickInput {
                active: true,
                ..Default::default()
            };
            let clicks = &mut input.gesture;
            assert!(!clicks.update(t, Smart, p, true, false));
            assert!(!clicks.update(t, Smart, p, true, true));
            assert!(!clicks.update(t, Smart, p, true, false));
            assert!(clicks.first.is_some());
            assert!(input.eligible_point(mode, point).is_none());
            assert!(input.gesture.first.is_none() && !input.gesture.ready && !input.active);
        }
    }

    #[test]
    fn direct_input_maps_only_extra_buttons() {
        for i in 0..8 {
            let mut raw = [0; 8];
            raw[i] = 0x80;
            assert_eq!(extended_bits(raw), if i < 5 { 0 } else { 1 << (i - 2) });
        }
        assert_eq!(extended_bits([0x7f; 8]), 0);
    }

    #[test]
    fn capture_and_reveal_require_a_new_press() {
        for (i, &button) in BUTTONS.iter().enumerate() {
            let bit = 1 << i;
            let mut sample = Sampler::default();
            assert_eq!(sample.transition(button, Some(3), bit), (false, None));
            assert_eq!(sample.transition(button, Some(3), 0), (false, None));
            assert_eq!(
                sample.transition(button, Some(3), bit),
                (false, Some((3, button)))
            );
            assert_eq!(sample.transition(button, None, bit), (false, None));
            assert!(!sample.transition(button, None, 0).0);
            assert!(sample.transition(button, None, bit).0);
            assert!(!sample.transition(button, None, bit).0);
        }
    }
}
