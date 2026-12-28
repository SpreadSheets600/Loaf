//! The widget: the cat in its bed, and the time.

use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, Layout, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, ViewportCommand,
    pos2, vec2,
};

use super::{App, WIDGET_SIZE};
use crate::{
    art::{self, Act},
    game::{self, Slot},
    loaf::Loaf,
    session::Phase,
    theme::{self, BERRY, CREAM, HONEY, INK, MUTED, PINK},
    words,
};

pub fn show(app: &mut App, ui: &mut Ui, loaf: &mut Loaf) {
    let whole = Rect::from_min_size(ui.max_rect().min, WIDGET_SIZE);
    let painter = ui.painter().clone();
    let phase = loaf.store.data.session.as_ref().map(|session| session.phase);
    let night = phase == Some(Phase::Focus);
    let (wall, shade) = theme::paint(&loaf.store.data.settings.look.wall);
    painter.rect_filled(whole, 0, theme::at_night(wall, night));
    painter.rect_filled(whole.with_min_y(whole.top() + 118.0), 0, theme::at_night(shade, night));

    // Under everything else, so that buttons win.
    let background = ui.interact(whole, ui.scope_id().with("background"), Sense::click_and_drag());
    if background.drag_started() {
        ui.send_viewport_cmd(ViewportCommand::StartDrag);
    }
    if background.double_clicked() {
        app.open_room(ui.ctx());
    }

    let bed = whole.min + vec2(22.0, 14.0);
    if let Some(item) = game::equipped(&loaf.store.data, Slot::Bed) {
        app.art.paint(&painter, item.sprite, bed, 2.0);
    }
    if let Some(cat) = game::equipped(&loaf.store.data, Slot::Cat) {
        // A walk needs the room, so the widget shows the cat pouncing instead.
        let act = match app.act(loaf) {
            Act::Walk => Act::Sit,
            act => act,
        };
        let sprite = art::cat(cat.id, act, app.frame());
        let scale = 2.0 * art::cat_scale(cat.id);
        let size = sprite.size() * scale;
        let feet = pos2(whole.center().x, bed.y + 122.0);
        let rect = Rect::from_min_size(feet - vec2(size.x / 2.0, size.y), size);
        app.art.fit(&painter, sprite, rect, false);
        let pet = ui.interact(rect.shrink(16.0), ui.scope_id().with("cat"), Sense::click());
        if pet.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            app.petted = Some(app.now);
        }
    }

    top_row(app, ui, loaf, whole);
    plate(app, ui, loaf, whole);
}

fn top_row(app: &mut App, ui: &mut Ui, loaf: &Loaf, whole: Rect) {
    let painter = ui.painter().clone();
    let coins = painter.layout_no_wrap(loaf.store.data.coins.to_string(), theme::title(22.0), INK);
    let pill = Rect::from_min_size(whole.min + vec2(8.0, 8.0), vec2(coins.size().x + 40.0, 28.0));
    painter.rect(pill, 14, CREAM, Stroke::new(2.0, INK), StrokeKind::Inside);
    app.art.paint(&painter, art::COIN, pill.min + vec2(7.0, 4.0), 1.4);
    painter.galley(pill.min + vec2(31.0, 14.0 - coins.size().y / 2.0), coins, INK);

    let corner =
        Rect::from_min_max(pos2(whole.right() - 90.0, whole.top() + 8.0), whole.right_top() + vec2(-8.0, 40.0));
    let mut row = ui.new_child(UiBuilder::new().max_rect(corner).layout(Layout::right_to_left(Align::Min)));
    if loaf.store.data.session.is_none() && theme::icon(&mut row, &app.art, art::CLOSE, "Quit Loaf").clicked() {
        row.send_viewport_cmd(ViewportCommand::Close);
    }
    if theme::icon(&mut row, &app.art, art::PAW, "Open the room").clicked() {
        app.open_room(ui.ctx());
    }
}

fn plate(app: &mut App, ui: &mut Ui, loaf: &mut Loaf, whole: Rect) {
    let painter = ui.painter().clone();
    let plate = Rect::from_min_max(whole.min + vec2(8.0, 176.0), whole.max - vec2(8.0, 8.0));
    painter.rect(plate, 18, CREAM, Stroke::new(2.5, INK), StrokeKind::Inside);
    let inner = plate.shrink2(vec2(14.0, 10.0));

    let data = &loaf.store.data;
    let session = data.session.as_ref();
    let left = session.map_or(u64::from(data.settings.focus_minutes) * 60_000, |session| session.left_ms);
    painter.text(inner.left_top(), Align2::LEFT_TOP, words::clock(left), theme::title(52.0), INK);

    let label = match session {
        None if !app.finished.is_empty() => app.finished.clone(),
        None if data.settings.subject.is_empty() => words::count(data.settings.rounds, "round"),
        None => format!("{}, {}", data.settings.subject, words::count(data.settings.rounds, "round")),
        Some(session) if session.phase == Phase::Break => {
            format!("Break, then round {} of {}", session.round + 1, session.rounds)
        }
        Some(_) if loaf.is_upset() && !app.strayed.is_empty() => format!("{} can wait", app.strayed),
        Some(session) if session.subject.is_empty() => "Focus".into(),
        Some(session) => session.subject.clone(),
    };
    let colour = if loaf.is_upset() { BERRY } else { INK };
    let mut job = egui::text::LayoutJob::simple_singleline(label, theme::text(15.0), colour);
    job.wrap.max_width = inner.width();
    job.wrap.max_rows = 1;
    let label = painter.layout_job(job);
    painter.galley(inner.left_top() + vec2(0.0, 58.0), label, colour);

    let bar = Rect::from_min_max(pos2(inner.left(), inner.bottom() - 12.0), inner.right_bottom());
    painter.rect(bar, 6, PINK, Stroke::new(1.5, INK), StrokeKind::Inside);
    if let Some(session) = session {
        let whole_phase = if session.phase == Phase::Focus { session.focus_ms } else { session.break_ms };
        let done = 1.0 - session.left_ms as f32 / whole_phase.max(1) as f32;
        let filled = bar.shrink(2.0);
        let filled = filled.with_max_x(filled.left() + filled.width() * done.clamp(0.0, 1.0));
        painter.rect_filled(filled, 4, if session.phase == Phase::Focus { HONEY } else { BERRY });
    }

    let side =
        Rect::from_min_max(pos2(inner.right() - 96.0, inner.top() + 8.0), pos2(inner.right(), inner.top() + 48.0));
    match session.map(|session| (session.phase, session.round, session.rounds)) {
        Some((Phase::Focus, round, rounds)) => {
            let words = format!("Round {round} of {rounds}");
            painter.text(side.right_center(), Align2::RIGHT_CENTER, words, theme::text(14.0), MUTED);
        }
        phase => {
            let mut row = ui.new_child(UiBuilder::new().max_rect(side).layout(Layout::right_to_left(Align::Center)));
            let words = if phase.is_some() { "Skip" } else { "Start" };
            let fill: Color32 = BERRY;
            if theme::button(&mut row, words, fill, 22.0).clicked() {
                if phase.is_some() {
                    loaf.skip_break();
                } else {
                    loaf.start();
                    app.room_open = false;
                }
            }
        }
    }
}
