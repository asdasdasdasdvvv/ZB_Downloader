//! zbdl.exe: the console build of ZB Downloader.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(zb::cli::run_cli(&args));
}
