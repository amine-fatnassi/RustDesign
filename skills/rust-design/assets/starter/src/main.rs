//! A native Windows app drawn with egui on the CPU.
//! `--screen <name>` opens a screen, `--theme <key>` and `--size 1220x660` change how it opens,
//! and `--shot file.png --after 1` saves a picture without showing a window.
#![windows_subsystem = "windows"]

mod app;
mod raster;
mod theme;
mod window;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    window::run(window::Start {
        title: "Harbor",
        screen: value("--screen"),
        theme: value("--theme").unwrap_or("ember".into()),
        size: value("--size").and_then(|s| { let (w, h) = s.split_once('x')?; Some((w.parse().ok()?, h.parse().ok()?)) }),
        shot: value("--shot").map(|f| (f, value("--after").and_then(|s| s.parse().ok()).unwrap_or(1.0))),
    });
}
