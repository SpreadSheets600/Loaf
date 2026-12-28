//! Other systems run the windows and the tests, for working on Loaf. Nothing is watched or blocked.

use std::{path::PathBuf, time::Duration};

pub type Handle = isize;

pub struct Window {
    pub handle: Handle,
    pub path: PathBuf,
    pub exe: String,
    pub title: String,
    pub front: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

pub fn windows() -> Vec<Window> {
    Vec::new()
}

pub fn minimise(_: Handle) {}

pub fn area_below(_: Handle, _: i32) -> Option<Area> {
    None
}

pub fn put_behind(_: Handle, _: Handle, _: Area) {}

pub fn idle() -> Duration {
    Duration::ZERO
}

pub fn today() -> String {
    let since = std::time::UNIX_EPOCH.elapsed().unwrap_or_default();
    crate::words::date((since.as_secs() / 86_400) as i64)
}

pub fn minute_of_day() -> u32 {
    let since = std::time::UNIX_EPOCH.elapsed().unwrap_or_default();
    (since.as_secs() % 86_400 / 60) as u32
}

pub fn product_name(_: &std::path::Path) -> Option<String> {
    None
}

pub fn own_window(_: &str) -> Option<Handle> {
    None
}

pub fn place_of(_: Handle) -> Option<(i32, i32)> {
    None
}

pub fn settle(_: Handle, _: Option<(i32, i32)>) {}

pub fn claim_instance() -> bool {
    true
}

pub fn summoned() -> bool {
    false
}

pub fn never_focus(_: Handle) {}

pub fn play(_: &'static [u8]) {}

pub fn still() -> bool {
    false
}
