#![windows_subsystem = "windows"]

mod art;
#[cfg_attr(not(windows), path = "desk_stub.rs")]
mod desk;
mod game;
mod loaf;
mod rules;
mod session;
mod sound;
mod store;
mod theme;
mod ui;
mod watch;
mod words;

use std::{
    env,
    path::PathBuf,
    sync::{Arc, Mutex},
    thread,
};

use eframe::egui::ViewportBuilder;
use loaf::Loaf;
use store::Store;

fn main() -> eframe::Result {
    if !desk::claim_instance() {
        return Ok(());
    }
    // Windows has APPDATA. Elsewhere Loaf only runs while being worked on.
    let folder = env::var_os("APPDATA").map_or_else(env::temp_dir, PathBuf::from);
    let store = Store::open(folder.join("io.github.spreadsheets600.loaf").join("loaf.json"))
        .expect("Loaf could not read its data");
    let shared = Arc::new(Mutex::new(Loaf::new(store)));
    let watched = Arc::clone(&shared);
    thread::spawn(move || watch::run(watched));

    let viewport = ViewportBuilder::default()
        .with_title(watch::WIDGET)
        .with_inner_size(ui::WIDGET_SIZE)
        .with_decorations(false)
        .with_resizable(false)
        .with_always_on_top()
        .with_taskbar(false)
        .with_icon(art::icon());
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native("Loaf", options, Box::new(|creation| Ok(Box::new(ui::App::new(&creation.egui_ctx, shared)))))
}
