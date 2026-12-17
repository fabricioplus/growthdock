//! Detección temporal de botones y activación con el ratón. La lectura extendida
//! solo se mantiene abierta al detectar o al utilizar un botón adicional.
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
    device: Option<win::ExtendedMouse>,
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
                    self.device = win::ExtendedMouse::open(window);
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
    use windows::{
        core::Interface,
        Win32::{
            Devices::HumanInterfaceDevice::{
                DirectInput8Create, GUID_SysMouse, IDirectInput8W, IDirectInputDevice8W,
                DIDATAFORMAT, DIMOUSESTATE2, DIRECTINPUT_VERSION, DISCL_BACKGROUND,
                DISCL_NONEXCLUSIVE,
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

    pub struct ExtendedMouse {
        mouse: IDirectInputDevice8W,
        _input: IDirectInput8W,
    }

    impl ExtendedMouse {
        pub fn open(window: &WebviewWindow) -> Option<Self> {
            let hwnd = HWND(window.hwnd().ok()?.0);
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
                let mut format = c_dfDIMouse2;
                mouse.SetDataFormat(&mut format).ok()?;
                mouse
                    .SetCooperativeLevel(hwnd, DISCL_NONEXCLUSIVE | DISCL_BACKGROUND)
                    .ok()?;
                mouse.Acquire().ok()?;
                Some(Self {
                    mouse,
                    _input: input,
                })
            }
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

    impl Drop for ExtendedMouse {
        fn drop(&mut self) {
            unsafe {
                let _ = self.mouse.Unacquire();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
