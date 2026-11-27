//! Zweck:    Grafische Oberfläche der RTK-Vermessung.
//! Hardware: Windows-PC, simpleRTK2B (u-blox ZED-F9P) an USB
//! Autor:    Johann Gerner
//!
//! Aufruf:   gnss-gui [--replay <Datei.ubx>] [--screenshots <Ordner>]

// ohne Konsolenfenster starten
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod map_stations;
mod tiles;
mod view_config;
mod view_dop_anim;
mod view_ephem;
mod view_map;
mod view_measure;
mod view_ntrip;
mod view_raw;
mod view_sky;
mod view_status;
mod view_time;
mod view_track;
mod view_update;
mod view_wizard;
mod widgets;

use std::path::PathBuf;

const WINDOW_SIZE: [f32; 2] = [1280.0, 820.0];
const WINDOW_MIN: [f32; 2] = [900.0, 600.0];
/// Programm-Icon für Fenster und Taskleiste
const ICON_PNG: &[u8] = include_bytes!("../../../icons/app.png");
const WINDOW_TITLE: &str = concat!("GNSS-Vermessung ", env!("CARGO_PKG_VERSION"));

fn icon() -> eframe::egui::IconData {
    match image::load_from_memory(ICON_PNG) {
        Ok(img) => {
            let rgba = img.to_rgba8();
            let (width, height) = rgba.dimensions();
            eframe::egui::IconData { rgba: rgba.into_raw(), width, height }
        }
        Err(_) => eframe::egui::IconData::default(),
    }
}

fn main() -> eframe::Result {
    let mut args = std::env::args_os().skip(1);
    let mut start = app::Start::default();
    while let Some(a) = args.next() {
        match a.to_str() {
            Some("--replay") => start.replay = args.next().map(PathBuf::from),
            Some("--screenshots") => start.screenshots = args.next().map(PathBuf::from),
            _ => {}
        }
    }
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size(WINDOW_SIZE)
            .with_min_inner_size(WINDOW_MIN)
            .with_icon(icon()),
        ..Default::default()
    };
    eframe::run_native(
        WINDOW_TITLE,
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, start)))),
    )
}
