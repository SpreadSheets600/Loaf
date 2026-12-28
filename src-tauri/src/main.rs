#![windows_subsystem = "windows"]

mod desk;
mod rules;
mod session;
mod store;
mod watch;

use std::{collections::BTreeMap, sync::Mutex, thread, time::Instant};

use serde::Serialize;
use session::{Phase, Session};
use store::{Day, Settings, Store};
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, State, WebviewWindow, WindowEvent, generate_context,
    generate_handler,
};

pub struct Loaf {
    pub store: Store,
    pub place: Option<(i32, i32)>,
    pub covering: Option<String>,
    pub upset_until: Option<Instant>,
}

type Shared<'a> = State<'a, Mutex<Loaf>>;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    session: Option<Session>,
    settings: Settings,
    today: Day,
    upset: bool,
    covering: Option<String>,
}

#[derive(Serialize)]
struct History {
    today: String,
    days: BTreeMap<String, Day>,
    names: BTreeMap<String, String>,
}

#[derive(Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Moment {
    Focus,
    Break,
    Done,
    Stray { name: String },
}

impl Loaf {
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            session: self.store.data.session.clone(),
            settings: self.store.data.settings.clone(),
            today: self.store.data.days.get(&desk::today()).cloned().unwrap_or_default(),
            upset: self.is_upset(),
            covering: self.covering.clone(),
        }
    }

    pub fn is_upset(&self) -> bool {
        self.covering.is_some() || self.upset_until.is_some_and(|until| Instant::now() < until)
    }

    pub fn save(&self) {
        if let Err(error) = self.store.save() {
            eprintln!("could not save: {error}");
        }
    }
}

fn tell(app: &AppHandle, snapshot: Snapshot, moment: Option<Moment>) {
    let _ = app.emit("state", snapshot);
    if let Some(moment) = moment {
        let _ = app.emit("moment", moment);
    }
}

#[tauri::command]
fn state(shared: Shared) -> Snapshot {
    shared.lock().unwrap().snapshot()
}

#[tauri::command]
fn history(shared: Shared) -> History {
    let loaf = shared.lock().unwrap();
    History { today: desk::today(), days: loaf.store.data.days.clone(), names: loaf.store.data.names.clone() }
}

#[tauri::command]
fn save(app: AppHandle, shared: Shared, settings: Settings) -> Snapshot {
    let mut loaf = shared.lock().unwrap();
    let mut settings = settings.tidy();
    let data = &mut loaf.store.data;
    if data.session.is_some() {
        settings.blocked_apps = data.settings.blocked_apps.clone();
        settings.blocked_sites = data.settings.blocked_sites.clone();
    }
    data.settings = settings;
    loaf.save();
    let snapshot = loaf.snapshot();
    drop(loaf);
    tell(&app, snapshot.clone(), None);
    snapshot
}

#[tauri::command]
fn start(app: AppHandle, shared: Shared) {
    let mut loaf = shared.lock().unwrap();
    if loaf.store.data.session.is_some() {
        return;
    }
    let settings = &loaf.store.data.settings;
    let minutes = |count: u32| u64::from(count) * 60_000;
    let session = Session::new(
        settings.subject.clone(),
        minutes(settings.focus_minutes),
        minutes(settings.break_minutes),
        settings.rounds,
    );
    loaf.store.data.session = Some(session);
    loaf.save();
    let snapshot = loaf.snapshot();
    drop(loaf);
    tell(&app, snapshot, Some(Moment::Focus));
    if let Some(home) = app.get_webview_window("home") {
        let _ = home.hide();
    }
}

#[tauri::command]
fn skip_break(shared: Shared) {
    if let Some(session) = &mut shared.lock().unwrap().store.data.session
        && session.phase == Phase::Break
    {
        session.left_ms = 0;
    }
}

#[tauri::command]
fn give_up(app: AppHandle, shared: Shared) {
    let mut loaf = shared.lock().unwrap();
    loaf.store.data.session = None;
    loaf.upset_until = None;
    loaf.save();
    let snapshot = loaf.snapshot();
    drop(loaf);
    tell(&app, snapshot, None);
}

#[tauri::command]
fn open_home(app: AppHandle) {
    if let Some(home) = app.get_webview_window("home") {
        let _ = home.show();
        let _ = home.unminimize();
        let _ = home.set_focus();
    }
}

#[tauri::command]
fn quit(app: AppHandle, shared: Shared) {
    if shared.lock().unwrap().store.data.session.is_none() {
        app.exit(0);
    }
}

fn settle(sill: &WebviewWindow, place: Option<(i32, i32)>) -> tauri::Result<()> {
    let size = sill.outer_size()?;
    let (width, height) = (size.width as i32, size.height as i32);
    if let Some((x, y)) = place
        && sill.monitor_from_point(f64::from(x + width / 2), f64::from(y + height / 2))?.is_some()
    {
        return sill.set_position(PhysicalPosition::new(x, y));
    }
    let Some(monitor) = sill.primary_monitor()? else { return Ok(()) };
    let area = monitor.work_area();
    let gap = (16.0 * monitor.scale_factor()) as i32;
    sill.set_position(PhysicalPosition::new(
        area.position.x + area.size.width as i32 - width - gap,
        area.position.y + area.size.height as i32 - height - gap,
    ))
}

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| open_home(app.clone())))
        .invoke_handler(generate_handler![state, history, save, start, skip_break, give_up, open_home, quit])
        .on_window_event(|window, event| match (event, window.label()) {
            (WindowEvent::Moved(place), "sill") => {
                let shared: Shared = window.state();
                shared.lock().unwrap().store.data.place = Some((place.x, place.y));
            }
            (WindowEvent::CloseRequested { api, .. }, label) => {
                api.prevent_close();
                match label {
                    "home" => drop(window.hide()),
                    "sill" => quit(window.app_handle().clone(), window.state()),
                    _ => {}
                }
            }
            _ => {}
        })
        .setup(|app| {
            let sill = app.get_webview_window("sill").ok_or("no widget")?;
            let cover = app.get_webview_window("cover").ok_or("no cover")?;
            let (place, resumes) = {
                let shared: Shared = app.state();
                let loaf = shared.lock().unwrap();
                (loaf.place, loaf.store.data.session.is_some())
            };
            settle(&sill, place)?;
            if !resumes {
                open_home(app.handle().clone());
            }
            let handles = (sill.hwnd()?.0 as isize, cover.hwnd()?.0 as isize);
            let handle = app.handle().clone();
            thread::spawn(move || watch::run(&handle, handles.0, handles.1));
            Ok(())
        })
        .build(generate_context!())
        .expect("Loaf could not start");
    let folder = app.path().app_data_dir().expect("Windows has no folder for the data of apps");
    let store = Store::open(folder.join("loaf.json")).expect("Loaf could not read its data");
    // Windows moves the widget while it is made, so where it was is kept apart from where it is.
    let place = store.data.place;
    app.manage(Mutex::new(Loaf { store, place, covering: None, upset_until: None }));
    app.run(|app, event| {
        if let tauri::RunEvent::Exit = event {
            app.state::<Mutex<Loaf>>().lock().unwrap().save();
        }
    });
}
