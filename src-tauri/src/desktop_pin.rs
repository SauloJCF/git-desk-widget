use std::sync::atomic::{AtomicBool, Ordering};
use tauri::WebviewWindow;

static IS_PINNED: AtomicBool = AtomicBool::new(true);

#[cfg(windows)]
mod win {
    use super::IS_PINNED;
    use std::ffi::c_void;
    use std::sync::atomic::Ordering;
    use tauri::WebviewWindow;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, GetWindowLongPtrW, SetForegroundWindow, SetWindowLongPtrW, SetWindowPos,
        ShowWindow, GWLP_HWNDPARENT, GWL_EXSTYLE, HWND_BOTTOM, HWND_TOP, SWP_FRAMECHANGED,
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SW_RESTORE, WINDOWPOS,
        WM_WINDOWPOSCHANGING, WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
    };

    const SUBCLASS_ID: usize = 0x6764_7731; // "gdw1"

    fn to_hwnd(window: &WebviewWindow) -> Result<HWND, String> {
        let raw = window
            .hwnd()
            .map_err(|e| format!("Falha ao obter HWND da janela: {e}"))?;
        Ok(raw.0 as *mut c_void)
    }

    unsafe fn find_progman() -> HWND {
        let class_name: Vec<u16> = "Progman\0".encode_utf16().collect();
        FindWindowW(class_name.as_ptr(), std::ptr::null())
    }

    unsafe extern "system" fn desktop_subclass_proc(
        hwnd: HWND,
        umsg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        _uidsubclass: usize,
        _dwrefdata: usize,
    ) -> LRESULT {
        if umsg == WM_WINDOWPOSCHANGING && IS_PINNED.load(Ordering::Relaxed) {
            let pos = lparam as *mut WINDOWPOS;
            if !pos.is_null() {
                // Mantém o widget sempre atrás das janelas normais quando fixado no desktop
                (*pos).hwndInsertAfter = HWND_BOTTOM;
                (*pos).flags &= !SWP_NOZORDER;
            }
        }
        DefSubclassProc(hwnd, umsg, wparam, lparam)
    }

    pub fn init(window: &WebviewWindow, pinned: bool) -> Result<(), String> {
        let hwnd = to_hwnd(window)?;
        unsafe {
            // Remove do Alt+Tab e da barra de tarefas marcando como tool window
            let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let new_style = (ex_style | WS_EX_TOOLWINDOW as isize) & !(WS_EX_APPWINDOW as isize);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_style);

            SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );

            SetWindowSubclass(hwnd, Some(desktop_subclass_proc), SUBCLASS_ID, 0);
        }

        set_pinned(window, pinned)
    }

    pub fn set_pinned(window: &WebviewWindow, pinned: bool) -> Result<(), String> {
        let hwnd = to_hwnd(window)?;
        IS_PINNED.store(pinned, Ordering::Relaxed);

        unsafe {
            if pinned {
                // Associa o Progman como owner para o widget continuar visível no Win+D
                let progman = find_progman();
                if !progman.is_null() {
                    SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, progman as isize);
                }

                SetWindowPos(
                    hwnd,
                    HWND_BOTTOM,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            } else {
                // Solta do desktop e traz para frente para mover, redimensionar ou configurar
                SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, 0);
                ShowWindow(hwnd, SW_RESTORE);
                SetWindowPos(hwnd, HWND_TOP, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
                SetForegroundWindow(hwnd);
            }
        }

        Ok(())
    }
}

pub fn init_desktop_pin(window: &WebviewWindow, pinned: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        win::init(window, pinned)
    }
    #[cfg(not(windows))]
    {
        let _ = window;
        IS_PINNED.store(pinned, Ordering::Relaxed);
        Ok(())
    }
}

pub fn set_desktop_pinned(window: &WebviewWindow, pinned: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        win::set_pinned(window, pinned)
    }
    #[cfg(not(windows))]
    {
        let _ = window;
        IS_PINNED.store(pinned, Ordering::Relaxed);
        Ok(())
    }
}

pub fn is_desktop_pinned() -> bool {
    IS_PINNED.load(Ordering::Relaxed)
}
