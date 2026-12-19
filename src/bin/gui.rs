#![windows_subsystem = "windows"]
//! ZB_Downloader.exe: the window.

fn main() {
    std::process::exit(zb::ui::run());
}
