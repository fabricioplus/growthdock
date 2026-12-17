//! El teclado usa WM_HOTKEY. Solo se comprueba el botón de ratón configurado
//! desde el bucle de detección del cursor que ya tiene el dock.
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};

static REVEAL: AtomicBool = AtomicBool::new(false);

pub fn request_reveal() {
    REVEAL.store(true, Ordering::Release);
}

pub fn take_request() -> bool {
    REVEAL.swap(false, Ordering::AcqRel)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MouseTrigger {
    #[default]
    Off,
    Middle,
    Back,
    Forward,
}

impl MouseTrigger {
    #[cfg(windows)]
    pub fn pressed(self) -> bool {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
            GetAsyncKeyState, VK_MBUTTON, VK_XBUTTON1, VK_XBUTTON2,
        };
        let button = match self {
            Self::Off => return false,
            Self::Middle => VK_MBUTTON,
            Self::Back => VK_XBUTTON1,
            Self::Forward => VK_XBUTTON2,
        };
        unsafe { GetAsyncKeyState(button as i32) < 0 }
    }

    #[cfg(not(windows))]
    pub fn pressed(self) -> bool {
        false
    }
}

#[cfg(windows)]
fn parse(value: &str) -> Result<(u32, u32), String> {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN, VK_F1, VK_SPACE,
    };
    let mut parts = value.split('+');
    let key = parts.next_back().unwrap_or_default();
    let mut mods = 0;
    for part in parts {
        let flag = match part {
            "Ctrl" => MOD_CONTROL,
            "Alt" => MOD_ALT,
            "Shift" => MOD_SHIFT,
            "Win" => MOD_WIN,
            _ => return Err("Modificador de teclado desconocido.".into()),
        };
        if mods & flag != 0 {
            return Err("El atajo tiene un modificador repetido.".into());
        }
        mods |= flag;
    }
    let vk = if let Some(n) = key.strip_prefix('F').and_then(|s| s.parse::<u32>().ok()) {
        if !(1..=24).contains(&n) || n == 12 {
            return Err("Elige una tecla de función entre F1 y F24, salvo F12.".into());
        }
        u32::from(VK_F1) + n - 1
    } else {
        if mods & (MOD_CONTROL | MOD_ALT | MOD_WIN) == 0 {
            return Err("Para una letra, número o espacio añade Ctrl, Alt o Win.".into());
        }
        match key.as_bytes() {
            [c @ (b'A'..=b'Z' | b'0'..=b'9')] => u32::from(*c),
            b"Space" => u32::from(VK_SPACE),
            _ => return Err("La tecla seleccionada no es válida.".into()),
        }
    };
    Ok((mods, vk))
}

pub struct Binding {
    #[cfg(windows)]
    thread_id: u32,
}

impl Binding {
    #[cfg(windows)]
    pub fn register(value: &str) -> Result<Option<Self>, String> {
        use std::ptr::null_mut;
        use windows_sys::Win32::{
            System::Threading::GetCurrentThreadId,
            UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey, MOD_NOREPEAT},
            UI::WindowsAndMessaging::{GetMessageW, PeekMessageW, MSG, PM_NOREMOVE, WM_HOTKEY},
        };
        if value.is_empty() {
            return Ok(None);
        }
        let (mods, vk) = parse(value)?;
        // RegisterHotKey y UnregisterHotKey deben ejecutarse en el mismo hilo.
        // GetMessageW duerme hasta que Windows entrega el atajo o se libera la asignación.
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::Builder::new()
            .name("dock-hotkey".into())
            .spawn(move || unsafe {
                let mut msg: MSG = std::mem::zeroed();
                PeekMessageW(&mut msg, null_mut(), 0, 0, PM_NOREMOVE);
                if RegisterHotKey(null_mut(), 1, mods | MOD_NOREPEAT, vk) == 0 {
                    let _ = tx.send(None);
                    return;
                }
                if tx.send(Some(GetCurrentThreadId())).is_ok() {
                    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                        if msg.message == WM_HOTKEY && msg.wParam == 1 {
                            request_reveal();
                        }
                    }
                }
                UnregisterHotKey(null_mut(), 1);
            })
            .map_err(|e| e.to_string())?;
        let thread_id = rx
            .recv()
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("Windows no pudo reservar {value}. Elige otra combinación."))?;
        Ok(Some(Self { thread_id }))
    }

    #[cfg(not(windows))]
    pub fn register(value: &str) -> Result<Option<Self>, String> {
        if value.is_empty() {
            Ok(None)
        } else {
            Err("Atajo disponible en Windows.".into())
        }
    }
}

#[cfg(windows)]
impl Drop for Binding {
    fn drop(&mut self) {
        use windows_sys::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_QUIT};
        unsafe {
            PostThreadMessageW(self.thread_id, WM_QUIT, 0, 0);
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    #[test]
    fn validate_hotkeys_without_reserving_typing_keys() {
        assert_eq!(parse("F8").unwrap(), (0, 0x77));
        assert_eq!(parse("Ctrl+Alt+D").unwrap(), (3, 68));
        assert_eq!(parse("Win+Shift+Space").unwrap(), (12, 32));
        assert!(Binding::register("").unwrap().is_none());
        for bad in [
            "D",
            "Shift+A",
            "Space",
            "Ctrl+Ctrl+X",
            "Win",
            "F12",
            "F25",
            "Ctrl+Tab",
            "Ctrl+",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
}
