use std::{
    collections::HashSet,
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

use crate::{
    desk::{self, Area, Handle, Window},
    game,
    loaf::{Loaf, Moment},
    rules::{self, Verdict},
    session::{Phase, Step},
};

const TICK: Duration = Duration::from_millis(250);
const LONGEST_TICK: Duration = Duration::from_secs(1);
const AWAY: Duration = Duration::from_secs(3 * 60);
const SAVE_EVERY: Duration = Duration::from_secs(15);
const SULK: Duration = Duration::from_secs(8);
const TABS: i32 = 88;
const TITLE_BAR: i32 = 32;
const STUBBORN_AFTER: u32 = 4;

#[derive(Default)]
struct Blocker {
    offending: HashSet<Handle>,
    armed: bool,
    in_front: Option<(Handle, u32)>,
}

struct Sweep {
    minimise: Vec<Handle>,
    cover: Option<(Area, String)>,
    strayed: Option<String>,
}

pub const WIDGET: &str = "Loaf";
pub const COVER: &str = "Loaf is in the way";

pub fn run(shared: Arc<Mutex<Loaf>>) {
    let mut blocker = Blocker::default();
    let mut last = Instant::now();
    let mut saved = Instant::now();
    let mut covered: Option<Area> = None;

    loop {
        thread::sleep(TICK);
        let elapsed = last.elapsed().min(LONGEST_TICK).as_millis() as u64;
        last = Instant::now();
        let windows = desk::windows();

        let mut loaf = shared.lock().unwrap();
        let mut moment = pass_time(&mut loaf, elapsed);
        count_apps(&mut loaf, &windows, elapsed);

        let focusing = loaf.store.data.session.as_ref().is_some_and(|session| session.phase == Phase::Focus);
        let sweep = if focusing { blocker.sweep(&loaf, &windows) } else { blocker.rest() };
        if let Some(name) = sweep.strayed {
            loaf.upset_until = Some(Instant::now() + SULK);
            loaf.store.data.days.entry(desk::today()).or_default().strays += 1;
            if let Some(session) = &mut loaf.store.data.session {
                session.strays += 1;
            }
            moment.get_or_insert(Moment::Stray { name });
        }
        let (area, name) = sweep.cover.unzip();
        loaf.covering = name;

        if moment.is_some() || saved.elapsed() > SAVE_EVERY {
            loaf.save();
            saved = Instant::now();
        }
        loaf.moments.extend(moment);
        drop(loaf);

        sweep.minimise.into_iter().for_each(desk::minimise);
        // The window of the cover is made after the name is set, so this may take a tick.
        if area != covered {
            covered = area.filter(|&area| put_cover(area));
        }
    }
}

fn put_cover(area: Area) -> bool {
    let Some((widget, cover)) = desk::own_window(WIDGET).zip(desk::own_window(COVER)) else { return false };
    desk::never_focus(cover);
    desk::put_behind(cover, widget, area);
    true
}

fn pass_time(loaf: &mut Loaf, elapsed: u64) -> Option<Moment> {
    let data = &mut loaf.store.data;
    let session = data.session.as_mut()?;
    let focusing = session.phase == Phase::Focus;
    let worked = elapsed.min(session.left_ms);
    let step = session.advance(elapsed);
    if focusing {
        let day = data.days.entry(desk::today()).or_default();
        day.focus_ms += worked;
        *day.subjects.entry(session.subject.clone()).or_default() += worked;
        if step != Step::Same {
            day.rounds += 1;
            let earned = session.focus_ms;
            game::reward(data, earned);
        }
    }
    match step {
        Step::Same => None,
        Step::Break => Some(Moment::Break),
        Step::Focus => Some(Moment::Focus),
        Step::Done => {
            data.session = None;
            loaf.upset_until = None;
            Some(Moment::Done)
        }
    }
}

fn count_apps(loaf: &mut Loaf, windows: &[Window], elapsed: u64) {
    let away = desk::idle() > AWAY;
    for window in windows.iter().filter(|window| !rules::is_system(&window.exe)) {
        let data = &mut loaf.store.data;
        if !data.names.contains_key(&window.exe) {
            let stem = || window.path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            data.names.insert(window.exe.clone(), desk::product_name(&window.path).unwrap_or_else(stem));
        }
        if window.front && !away {
            let day = data.days.entry(desk::today()).or_default();
            *day.apps.entry(window.exe.clone()).or_default() += elapsed;
        }
    }
}

impl Blocker {
    fn rest(&mut self) -> Sweep {
        *self = Self::default();
        Sweep { minimise: Vec::new(), cover: None, strayed: None }
    }

    fn sweep(&mut self, loaf: &Loaf, windows: &[Window]) -> Sweep {
        let data = &loaf.store.data;
        let mut sweep = Sweep { minimise: Vec::new(), cover: None, strayed: None };
        let mut offending = HashSet::new();
        let mut refusing = None;
        for window in windows {
            let app_name = || data.names.get(&window.exe).cloned().unwrap_or_else(|| window.exe.clone());
            let name = match rules::judge(&data.settings, &window.exe, &window.title, window.front) {
                Verdict::Fine => continue,
                Verdict::Cover(site) => {
                    sweep.cover = desk::area_below(window.handle, TABS).map(|area| (area, site.clone()));
                    site
                }
                Verdict::Minimise => {
                    sweep.minimise.push(window.handle);
                    if window.front {
                        let ticks = match self.in_front {
                            Some((handle, ticks)) if handle == window.handle => ticks + 1,
                            _ => 1,
                        };
                        refusing = Some((window.handle, ticks));
                        if ticks > STUBBORN_AFTER {
                            sweep.cover = desk::area_below(window.handle, TITLE_BAR).map(|area| (area, app_name()));
                        }
                    }
                    app_name()
                }
            };
            offending.insert(window.handle);
            if self.armed && !self.offending.contains(&window.handle) {
                sweep.strayed = Some(name);
            }
        }
        self.offending = offending;
        self.in_front = refusing;
        self.armed = true;
        sweep
    }
}
