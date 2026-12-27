#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(target_os = "linux")]
mod decoder;
#[cfg(target_os = "linux")]
mod gtk;
#[cfg(target_os = "linux")]
mod linux;
mod session;
mod transport;
#[cfg(windows)]
mod win;

fn main() {
    #[cfg(target_os = "linux")]
    linux::run();
    #[cfg(windows)]
    if let Err(e) = win::run() {
        let _ = sdl2::messagebox::show_simple_message_box(
            sdl2::messagebox::MessageBoxFlag::ERROR,
            "Tahu Mirror",
            &e,
            None,
        );
    }
}
