//! The drawers beside the room.

use eframe::egui::{
    self, Align, Color32, CursorIcon, Key, Layout, Rect, RichText, Role, ScrollArea, Sense, Stroke, StrokeKind, Ui,
    WidgetInfo, vec2,
};

use super::App;
use crate::{
    art, desk,
    game::{self, Item},
    loaf::Loaf,
    session::Phase,
    store::Settings,
    theme::{self, BERRY, CREAM, HONEY, INK, MUTED, PINK},
    words,
};

const HOLD_SECONDS: f64 = 30.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Focus,
    Shop,
    Stats,
    Blocked,
    Cozy,
}

pub const TABS: [(Tab, &str); 5] =
    [(Tab::Focus, "Focus"), (Tab::Shop, "Shop"), (Tab::Stats, "Stats"), (Tab::Blocked, "Blocked"), (Tab::Cozy, "Cozy")];

pub fn show(app: &mut App, ui: &mut Ui, loaf: &mut Loaf) {
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (tab, name) in TABS {
            let fill = if app.tab == tab { PINK } else { CREAM };
            if theme::button(ui, name, fill, 18.0).clicked() {
                app.tab = tab;
            }
        }
    });
    ui.add_space(8.0);
    ScrollArea::vertical().id_salt(app.tab as u8).auto_shrink(false).show(ui, |ui| match app.tab {
        Tab::Focus => focus(app, ui, loaf),
        Tab::Shop => shop(app, ui, loaf),
        Tab::Stats => stats(ui, loaf),
        Tab::Blocked => blocked(app, ui, loaf),
        Tab::Cozy => cozy(ui, loaf),
    });
}

fn heading(ui: &mut Ui, words: &str) {
    ui.add_space(6.0);
    ui.label(RichText::new(words).font(theme::title(24.0)));
}

fn quiet(ui: &mut Ui, words: impl Into<String>) {
    ui.label(RichText::new(words).color(MUTED));
}

fn until(ms: u64) -> String {
    words::time_of_day(desk::minute_of_day(), ms)
}

fn focus(app: &mut App, ui: &mut Ui, loaf: &mut Loaf) {
    let Some(session) = loaf.store.data.session.clone() else { return plan(app, ui, loaf) };
    ui.vertical_centered(|ui| {
        ui.label(RichText::new(words::clock(session.left_ms)).font(theme::title(92.0)));
        let end = until(words::session_left(&session));
        if session.phase == Phase::Break {
            heading(ui, &format!("Break. Round {} of {} is next.", session.round + 1, session.rounds));
            quiet(ui, format!("All done at {end}."));
            if theme::button(ui, &format!("Start round {}", session.round + 1), BERRY, 26.0).clicked() {
                loaf.skip_break();
            }
        } else {
            let subject = if session.subject.is_empty() { "Focus" } else { &session.subject };
            heading(ui, &format!("{subject}, round {} of {}", session.round, session.rounds));
            if session.round == session.rounds {
                quiet(ui, format!("Last round. All done at {end}."));
            } else {
                quiet(ui, format!("Break at {}, all done at {end}.", until(session.left_ms)));
            }
            quiet(ui, format!("This round earns {} coins.", session.focus_ms / 60_000));
        }
        ui.add_space(24.0);
        hold(app, ui, loaf);
    });
}

/// The one way out of a session.
fn hold(app: &mut App, ui: &mut Ui, loaf: &mut Loaf) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width() - 40.0, 40.0), Sense::click_and_drag());
    let label = format!("Hold for {HOLD_SECONDS} seconds to give up");
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
    let keys = response.has_focus() && ui.input(|input| input.key_down(Key::Space) || input.key_down(Key::Enter));
    let holding = response.is_pointer_button_down_on() || keys;
    let held = if holding { app.now - *app.held_since.get_or_insert(app.now) } else { 0.0 };
    if !holding {
        app.held_since = None;
    }
    let painter = ui.painter();
    painter.rect(rect, 18, CREAM, Stroke::new(2.0, INK), StrokeKind::Inside);
    if holding {
        ui.ctx().request_repaint();
        let part = (held / HOLD_SECONDS).min(1.0) as f32;
        let inner = rect.shrink(3.0);
        painter.rect_filled(inner.with_max_x(inner.left() + inner.width() * part), 15, PINK);
    }
    if response.has_focus() {
        painter.rect_stroke(rect.expand(3.0), 20, Stroke::new(2.0, BERRY), StrokeKind::Outside);
    }
    let words = if holding { format!("Keep holding, {}", (HOLD_SECONDS - held).ceil()) } else { label };
    painter.text(rect.center(), egui::Align2::CENTER_CENTER, words, theme::text(15.0), INK);
    if held >= HOLD_SECONDS {
        app.held_since = None;
        loaf.give_up();
    }
}

fn plan(app: &mut App, ui: &mut Ui, loaf: &mut Loaf) {
    let mut settings = loaf.store.data.settings.clone();
    heading(ui, "What are you studying?");
    let subject = app.subject.get_or_insert_with(|| settings.subject.clone());
    let field = egui::TextEdit::singleline(subject)
        .hint_text("Physics, chapter 4")
        .char_limit(60)
        .margin(vec2(12.0, 9.0))
        .desired_width(f32::INFINITY);
    if ui.add(field).changed() {
        settings.subject.clone_from(subject);
    }
    ui.add_space(8.0);
    stepper(app, ui, "Focus", &mut settings.focus_minutes, 5, 5..=180, "min");
    stepper(app, ui, "Break", &mut settings.break_minutes, 5, 0..=60, "min");
    stepper(app, ui, "Rounds", &mut settings.rounds, 1, 1..=8, "");
    let changed = differs(&settings, &loaf.store.data.settings);
    ui.add_space(12.0);
    let whole = settings.rounds * settings.focus_minutes + (settings.rounds - 1) * settings.break_minutes;
    let ms = u64::from(whole) * 60_000;
    ui.vertical_centered(|ui| {
        let start = theme::button(ui, "Start studying", BERRY, 30.0).clicked();
        if changed || start {
            loaf.change(settings.clone());
        }
        if start {
            app.subject = None;
            loaf.start();
            app.room_open = false;
        }
        ui.add_space(8.0);
        let apps = words::count(settings.blocked_apps.len() as u32, "app");
        let sites = words::count(settings.blocked_sites.len() as u32, "site");
        let rounds = settings.rounds * settings.focus_minutes;
        quiet(
            ui,
            format!(
                "{} in all, until {}. {apps} and {sites} stay shut while you focus, and there is no pause. \
                 Finishing earns {rounds} coins.",
                words::duration(ms),
                until(ms)
            ),
        );
    });
}

fn differs(a: &Settings, b: &Settings) -> bool {
    (&a.subject, a.focus_minutes, a.break_minutes, a.rounds) != (&b.subject, b.focus_minutes, b.break_minutes, b.rounds)
}

fn stepper(
    app: &App,
    ui: &mut Ui,
    name: &str,
    value: &mut u32,
    step: u32,
    range: std::ops::RangeInclusive<u32>,
    unit: &str,
) {
    ui.horizontal(|ui| {
        ui.add_sized([110.0, 30.0], egui::Label::new(RichText::new(name).font(theme::text(17.0))));
        ui.add_enabled_ui(*value > *range.start(), |ui| {
            if theme::icon(ui, &app.art, art::MINUS, &format!("Less: {name}")).clicked() {
                *value = value.saturating_sub(step).max(*range.start());
            }
        });
        let words = RichText::new(format!("{value} {unit}")).font(theme::title(26.0));
        ui.add_sized([90.0, 30.0], egui::Label::new(words));
        ui.add_enabled_ui(*value < *range.end(), |ui| {
            if theme::icon(ui, &app.art, art::PLUS, &format!("More: {name}")).clicked() {
                *value = (*value + step).min(*range.end());
            }
        });
    });
}

fn shop(app: &mut App, ui: &mut Ui, loaf: &mut Loaf) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::hover());
        app.art.paint(ui.painter(), art::COIN, rect.min, 2.0);
        ui.label(RichText::new(format!("{} coins", loaf.store.data.coins)).font(theme::title(30.0)));
    });
    quiet(ui, "Each minute of a finished focus round is one coin.");
    let mut chosen = None;
    for (slot, name) in game::SLOTS {
        heading(ui, name);
        ui.horizontal_wrapped(|ui| {
            for item in game::ITEMS.iter().filter(|item| item.slot == slot) {
                if card(app, ui, loaf, item) {
                    chosen = Some(item);
                }
            }
        });
    }
    if let Some(item) = chosen
        && game::choose(&mut loaf.store.data, item)
    {
        loaf.save();
    }
}

fn card(app: &App, ui: &mut Ui, loaf: &Loaf, item: &Item) -> bool {
    let data = &loaf.store.data;
    let owned = game::owns(data, item);
    let here = game::equipped(data, item.slot).is_some_and(|other| other.id == item.id);
    let affordable = owned || data.coins >= item.price;
    let state = match (owned, here, item.slot.required()) {
        (true, true, true) => "In the room".to_owned(),
        (true, true, false) => "Put away".to_owned(),
        (true, false, _) => "Use".to_owned(),
        (false, ..) => format!("{} coins", item.price),
    };
    let sense = if affordable { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(vec2(110.0, 118.0), sense);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, affordable, format!("{}, {state}", item.name)));
    let painter = ui.painter();
    let fill = if here {
        PINK
    } else if affordable {
        CREAM
    } else {
        Color32::from_rgb(232, 219, 204)
    };
    let lit = affordable && (response.hovered() || response.has_focus());
    painter.rect(
        rect,
        16,
        fill,
        Stroke::new(if lit { 3.0 } else { 2.0 }, if lit { BERRY } else { INK }),
        StrokeKind::Inside,
    );
    let size = item.sprite.size();
    let scale = (90.0 / size.x).min(64.0 / size.y).min(2.0);
    let picture = Rect::from_center_size(rect.center_top() + vec2(0.0, 42.0), size * scale);
    app.art.fit(painter, item.sprite, picture, false);
    let centre = egui::Align2::CENTER_CENTER;
    painter.text(rect.center_bottom() - vec2(0.0, 32.0), centre, item.name, theme::text(13.0), INK);
    painter.text(
        rect.center_bottom() - vec2(0.0, 14.0),
        centre,
        &state,
        theme::title(18.0),
        if owned { MUTED } else { INK },
    );
    let response = if affordable { response.on_hover_cursor(CursorIcon::PointingHand) } else { response };
    response.clicked()
}

fn ranking(ui: &mut Ui, title: &str, rows: &[(String, u64)], empty: &str) {
    heading(ui, title);
    if rows.is_empty() {
        quiet(ui, empty);
    }
    let most = rows.first().map_or(1, |row| row.1).max(1);
    for (name, ms) in rows.iter().take(8) {
        ui.horizontal(|ui| {
            ui.label(name);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| quiet(ui, words::duration(*ms)));
        });
        let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 8.0), Sense::hover());
        ui.painter().rect_filled(bar.with_max_x(bar.left() + bar.width() * (*ms as f32 / most as f32)), 4, HONEY);
    }
}

fn stats(ui: &mut Ui, loaf: &Loaf) {
    let data = &loaf.store.data;
    let today = desk::today();
    let week = words::last_days(&today, 7);
    let day = data.days.get(&today);
    let figures = [
        (words::duration(day.map_or(0, |day| day.focus_ms)), "focused today"),
        (words::count(words::streak(&data.days, &today), "day"), "in a row"),
        (words::count(day.map_or(0, |day| day.strays), "time"), "distracted today"),
    ];
    ui.columns(3, |columns| {
        for (column, (value, words)) in columns.iter_mut().zip(figures) {
            column.vertical_centered(|ui| {
                ui.label(RichText::new(value).font(theme::title(28.0)));
                quiet(ui, words);
            });
        }
    });

    heading(ui, "Focus, last 7 days");
    let focused = |name: &String| data.days.get(name).map_or(0, |day| day.focus_ms);
    let most = week.iter().map(focused).max().unwrap_or(0).max(1);
    let (chart, _) = ui.allocate_exact_size(vec2(ui.available_width(), 130.0), Sense::hover());
    let wide = chart.width() / 7.0;
    for (index, name) in week.iter().enumerate() {
        let left = chart.left() + wide * index as f32;
        let part = focused(name) as f32 / most as f32;
        let column = Rect::from_min_max(
            egui::pos2(left + 6.0, chart.bottom() - 22.0 - 100.0 * part),
            egui::pos2(left + wide - 6.0, chart.bottom() - 20.0),
        );
        let is_today = *name == today;
        ui.painter().rect_filled(column, 6, if is_today { BERRY } else { HONEY });
        let label = if is_today { "Today" } else { words::weekday(name) };
        let foot = egui::pos2(column.center().x, chart.bottom() - 8.0);
        ui.painter().text(foot, egui::Align2::CENTER_CENTER, label, theme::text(12.0), MUTED);
        let entry = data.days.get(name);
        ui.interact(column.with_min_y(chart.top()), ui.scope_id().with(name), Sense::hover()).on_hover_text(format!(
            "{}, {} finished, distracted {}",
            words::duration(focused(name)),
            words::count(entry.map_or(0, |day| day.rounds), "round"),
            words::count(entry.map_or(0, |day| day.strays), "time"),
        ));
    }

    let days = || week.iter().filter_map(|name| data.days.get(name));
    let subjects: Vec<_> = words::total(days().map(|day| &day.subjects))
        .into_iter()
        .map(|(name, ms)| (if name.is_empty() { "No subject".into() } else { name }, ms))
        .collect();
    let apps: Vec<_> = words::total(days().map(|day| &day.apps))
        .into_iter()
        .map(|(exe, ms)| (words::app_name(&exe, &data.names), ms))
        .collect();
    ranking(ui, "Subjects, last 7 days", &subjects, "Finish a round and its subject shows up here.");
    ranking(
        ui,
        "Apps, last 7 days",
        &apps,
        "Loaf counts the app in front while it is open. Nothing leaves this computer.",
    );
}

/// A field that blocks what is typed into it.
fn adder(ui: &mut Ui, text: &mut String, hint: &str) -> Option<String> {
    ui.horizontal(|ui| {
        let field = egui::TextEdit::singleline(text).hint_text(hint).char_limit(80).margin(vec2(10.0, 7.0));
        let entered =
            ui.add(field.desired_width(220.0)).lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
        let pressed = theme::button(ui, "Block", PINK, 18.0).clicked();
        ((entered || pressed) && !text.trim().is_empty()).then(|| std::mem::take(text))
    })
    .inner
}

fn blocked(app: &mut App, ui: &mut Ui, loaf: &mut Loaf) {
    let data = &loaf.store.data;
    let locked = data.session.is_some();
    let mut settings = data.settings.clone();
    let mut changed = false;
    if locked {
        ui.label(RichText::new("Locked until this session ends.").color(BERRY));
    }

    heading(ui, "Sites");
    quiet(ui, "Covered when a browser tab has one of these in its title.");
    ui.add_enabled_ui(!locked, |ui| {
        if let Some(site) = adder(ui, &mut app.add_site, "Pinterest") {
            settings.blocked_sites.push(site);
            changed = true;
        }
        ui.horizontal_wrapped(|ui| {
            for site in settings.blocked_sites.clone() {
                if theme::button(ui, &format!("{site}  x"), CREAM, 16.0).on_hover_text("Unblock").clicked() {
                    settings.blocked_sites.retain(|other| *other != site);
                    changed = true;
                }
            }
        });
    });

    heading(ui, "Apps");
    quiet(ui, "Minimised the moment they open. Apps you use turn up in this list.");
    let names = &loaf.store.data.names;
    let mut apps: Vec<(String, bool)> = settings.blocked_apps.iter().map(|exe| (exe.clone(), true)).collect();
    apps.extend(names.keys().filter(|exe| !settings.blocked_apps.contains(exe)).map(|exe| (exe.clone(), false)));
    apps.sort_by_key(|(exe, blocked)| (!blocked, words::app_name(exe, names).to_lowercase()));
    ui.add_enabled_ui(!locked, |ui| {
        if let Some(app) = adder(ui, &mut app.add_app, "spotify.exe") {
            settings.blocked_apps.push(app);
            changed = true;
        }
        for (exe, was) in apps {
            let mut on = was;
            let label = format!("{}  ({exe})", words::app_name(&exe, names));
            if ui.checkbox(&mut on, label).changed() {
                if on {
                    settings.blocked_apps.push(exe);
                } else {
                    settings.blocked_apps.retain(|other| *other != exe);
                }
                changed = true;
            }
        }
    });
    if changed {
        loaf.change(settings);
    }
}

fn cozy(ui: &mut Ui, loaf: &mut Loaf) {
    let mut settings = loaf.store.data.settings.clone();
    let mut changed = false;
    heading(ui, "Wall paint");
    ui.horizontal(|ui| {
        for (wall, name) in theme::WALLS {
            if theme::button(ui, name, theme::paint(wall).0, 20.0).clicked() {
                settings.look.wall = wall.into();
                changed = true;
            }
        }
    });
    heading(ui, "Sounds");
    changed |=
        ui.checkbox(&mut settings.sounds, "Play a tune when a round starts or ends, and when you stray").changed();
    heading(ui, "Art");
    quiet(ui, "Oreo by Aichan_owo. The other cats, the furniture and the buttons by ToffeeCraft.");
    if changed {
        loaf.change(settings);
    }
}
