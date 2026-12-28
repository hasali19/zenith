use flutter_desktop_messenger::FlutterDesktopMessenger;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect, MoveWindow, SetParent, WM_ACTIVATE, WM_FONTCHANGE, WM_SIZE,
};

use crate::flutter_windows::FlutterDesktopViewController;

pub struct FlutterWindowBinding {
    window: HWND,
    // Unregister callbacks before destroying the Flutter engine.
    pub messenger: FlutterDesktopMessenger,
    // The subclass callback needs a stable address even when the binding moves.
    _view_controller: Box<FlutterDesktopViewController>,
}

impl FlutterWindowBinding {
    pub fn window(&self) -> HWND {
        self.window
    }

    #[must_use = "this should usually stay alive until the application exits"]
    pub fn new(
        view_controller: Box<FlutterDesktopViewController>,
        window: HWND,
    ) -> FlutterWindowBinding {
        let view_window = view_controller.view().hwnd();

        unsafe {
            let _ = SetParent(view_window, Some(window));

            let mut rect = RECT::default();
            GetClientRect(window, &mut rect).unwrap();

            MoveWindow(
                view_window,
                rect.left,
                rect.top,
                rect.right - rect.left,
                rect.bottom - rect.top,
                true,
            )
            .unwrap();

            let _ = SetFocus(Some(view_window));

            SetWindowSubclass(
                window,
                Some(subclass_proc),
                424242,
                view_controller.as_ref() as *const FlutterDesktopViewController as usize,
            )
            .ok()
            .unwrap();
        }

        FlutterWindowBinding {
            window,
            messenger: view_controller.engine().create_messenger(),
            _view_controller: view_controller,
        }
    }
}

impl Drop for FlutterWindowBinding {
    fn drop(&mut self) {
        let _ = unsafe { RemoveWindowSubclass(self.window, Some(subclass_proc), 424242) };
    }
}

unsafe extern "system" fn subclass_proc(
    hwnd: HWND,
    umsg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _uidsubclass: usize,
    dwrefdata: usize,
) -> LRESULT {
    let view_controller = (dwrefdata as *const FlutterDesktopViewController)
        .as_ref()
        .unwrap();

    if let Some(result) = view_controller.handle_top_level_window_proc(hwnd, umsg, wparam, lparam) {
        return result;
    }

    match umsg {
        WM_SIZE => {
            let mut rect = RECT::default();
            GetClientRect(hwnd, &mut rect).unwrap();
            MoveWindow(
                view_controller.view().hwnd(),
                rect.left,
                rect.top,
                rect.right - rect.left,
                rect.bottom - rect.top,
                true,
            )
            .unwrap();
            return LRESULT(0);
        }
        WM_ACTIVATE => {
            let _ = SetFocus(Some(view_controller.view().hwnd()));
            return LRESULT(0);
        }
        WM_FONTCHANGE => view_controller.engine().reload_system_fonts(),
        _ => {}
    }

    DefSubclassProc(hwnd, umsg, wparam, lparam)
}
