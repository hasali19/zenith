#![windows_subsystem = "windows"]

mod flutter_window_binding;
mod flutter_windows;
mod window_placement;

use std::fs;

use flutter_desktop_messenger::codec::EncodableValue;
use map_macro::btree_map;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use rfd::FileDialog;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{LoadIconW, SendMessageW, ICON_SMALL, WM_SETICON};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Fullscreen, Window, WindowId};

use crate::flutter_window_binding::FlutterWindowBinding;
use crate::flutter_windows::FlutterDesktopViewController;

/// See resource.h
const IDI_APP_ICON: PCWSTR = PCWSTR(101usize as _);

fn set_window_icon(window: HWND) {
    unsafe {
        let hinstance = GetModuleHandleW(None).unwrap();
        let icon = LoadIconW(Some(hinstance.into()), IDI_APP_ICON).unwrap();
        SendMessageW(
            window,
            WM_SETICON,
            Some(WPARAM(ICON_SMALL as _)),
            Some(LPARAM(icon.0 as isize)),
        );
    }
}

struct App {
    binding: Option<FlutterWindowBinding>,
    placement_path: std::path::PathBuf,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.binding.is_some() {
            return;
        }

        let attributes = Window::default_attributes()
            .with_title("Zenith")
            .with_inner_size(LogicalSize::new(1280, 720))
            .with_min_inner_size(LogicalSize::new(300, 300))
            .with_visible(false);
        let window = event_loop.create_window(attributes).unwrap();

        let window_handle = match window.window_handle().unwrap().as_raw() {
            RawWindowHandle::Win32(handle) => HWND(handle.hwnd.get() as *mut _),
            _ => unreachable!(),
        };

        set_window_icon(window_handle);

        if let Err(e) = window_placement::try_restore(&self.placement_path, window_handle) {
            eprintln!("failed to restore window placement state: {e}");
        }

        window.set_visible(true);

        let window_size = window.inner_size();

        let view_controller = Box::new(FlutterDesktopViewController::new(
            window_size.width as i32,
            window_size.height as i32,
        ));

        let binding = FlutterWindowBinding::new(view_controller, window_handle);

        binding
            .messenger
            .set_callback(
                "zenith.hasali.uk/windowing",
                move |name, args, reply| match name {
                    "isWindowed" => {
                        reply.success(&EncodableValue::Bool(true));
                    }
                    "setFullscreen" => {
                        window.set_fullscreen(
                            args.as_bool()
                                .expect("setFullscreen arg must be bool")
                                .then_some(Fullscreen::Borderless(None)),
                        );
                        reply.success(&EncodableValue::Null);
                    }
                    _ => {
                        reply.not_implemented();
                    }
                },
            );

        binding
            .messenger
            .set_callback(
                "zenith.hasali.dev/platform",
                move |name, _args, reply| match name {
                    "showFilePicker" => {
                        let file = FileDialog::new().pick_file();

                        let Some(path) = file else {
                            reply.success(&EncodableValue::Null);
                            return;
                        };

                        let file_name = path.file_name().unwrap().to_str().unwrap();
                        let bytes = fs::read(&path).unwrap();

                        reply.success(&EncodableValue::Map(btree_map! {
                        EncodableValue::Str("name") => EncodableValue::Str(file_name),
                        EncodableValue::Str("path") => EncodableValue::Str(path.to_str().unwrap()),
                        EncodableValue::Str("bytes") => EncodableValue::U8List(bytes),
                    }));
                    }
                    _ => {
                        reply.not_implemented();
                    }
                },
            );

        self.binding = Some(binding);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        if let WindowEvent::CloseRequested = event {
            event_loop.exit();
        }
    }

    fn exiting(&mut self, _: &ActiveEventLoop) {
        if let Some(binding) = &self.binding {
            if let Err(e) = window_placement::try_save(&self.placement_path, binding.window()) {
                eprintln!("failed to save window placement state: {e}");
            }
        }
    }
}

fn main() {
    let mut app = App {
        binding: None,
        placement_path: dirs::data_local_dir()
            .unwrap()
            .join("Zenith/windowplacement"),
    };
    EventLoop::new().unwrap().run_app(&mut app).unwrap();
}
