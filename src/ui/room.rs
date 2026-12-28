//! The room: a corner seen from above, with what has been bought standing in it.

use eframe::egui::{
    self, CentralPanel, Color32, CursorIcon, Painter, Panel, Pos2, Rect, Sense, Shape, Stroke, Ui, pos2, vec2,
};

use super::{App, panel};
use crate::{
    art::{self, Act},
    game::{self, Slot},
    loaf::Loaf,
    session::Phase,
    theme::{self, INK},
};

/// The room in the pixels of its art.
const SIZE: egui::Vec2 = vec2(320.0, 296.0);

pub fn show(app: &mut App, ui: &mut Ui, loaf: &mut Loaf) {
    Panel::right("panel").exact_size(380.0).resizable(false).show(ui, |ui| panel::show(app, ui, loaf));
    let night = loaf.store.data.session.as_ref().is_some_and(|session| session.phase == Phase::Focus);
    let (wall, _) = theme::paint(&loaf.store.data.settings.look.wall);
    let frame = egui::Frame::new().fill(theme::at_night(wall, night).lerp_to_gamma(Color32::BLACK, 0.12));
    CentralPanel::default().frame(frame).show(ui, |ui| {
        let space = ui.max_rect();
        // Whole screen pixels for each pixel of art, or the art turns uneven.
        let dense = ui.ctx().pixels_per_point();
        let fits = (space.width() / SIZE.x).min(space.height() / SIZE.y);
        let scale = (fits * dense).floor().max(1.0) / dense;
        let origin = space.center() - SIZE * scale / 2.0;
        draw(app, ui, loaf, origin.round(), scale, night);
    });
}

fn draw(app: &mut App, ui: &mut Ui, loaf: &Loaf, origin: Pos2, scale: f32, night: bool) {
    let painter = ui.painter().clone();
    let at = |x: f32, y: f32| origin + vec2(x, y) * scale;
    shell(&painter, &loaf.store.data.settings.look.wall, night, &at, scale);

    let data = &loaf.store.data;
    let put = |slot: Slot, x: f32, y: f32| {
        if let Some(item) = game::equipped(data, slot) {
            app.art.paint(&painter, item.sprite, at(x, y), scale);
        }
    };
    // From the back of the room to the front.
    put(Slot::Window, 34.0, 56.0);
    put(Slot::Art, 106.0, 44.0);
    put(Slot::Shelf, 198.0, 66.0);
    put(Slot::Plant, 138.0, 44.0);
    put(Slot::Tower, 16.0, 132.0);
    put(Slot::Post, 250.0, 166.0);
    put(Slot::Bed, 105.0, 166.0);

    let Some(cat) = game::equipped(data, Slot::Cat) else { return };
    let mut act = app.act(loaf);
    // Only Oreo has a walk. The others play where they sit.
    if act == Act::Walk && cat.id != "oreo" {
        act = Act::Play;
    }
    let (mut feet, mut mirrored) = (vec2(160.0, 222.0), false);
    if act == Act::Walk {
        let way = (app.now % 6.0 / 6.0) as f32;
        let there = 1.0 - (way * 2.0 - 1.0).abs();
        feet = vec2(90.0 + 140.0 * there, 262.0);
        mirrored = way > 0.5;
    }
    let sprite = art::cat(cat.id, act, app.frame());
    let size = sprite.size() * art::cat_scale(cat.id);
    let rect = Rect::from_min_size(at(feet.x - size.x / 2.0, feet.y - size.y), size * scale);
    app.art.fit(&painter, sprite, rect, mirrored);
    let pet = ui.interact(rect.shrink(8.0 * scale), ui.scope_id().with("cat"), Sense::click());

    let put = |slot: Slot, x: f32, y: f32| {
        if let Some(item) = game::equipped(data, slot) {
            app.art.paint(&painter, item.sprite, at(x, y), scale);
        }
    };
    put(Slot::Bowl, 62.0, 222.0);
    put(Slot::Toy, 222.0, 246.0);

    if pet.on_hover_cursor(CursorIcon::PointingHand).on_hover_text("Pet").clicked() {
        app.petted = Some(app.now);
    }
}

/// Two walls and a floor, in flat colours.
fn shell(painter: &Painter, wall: &str, night: bool, at: &dyn Fn(f32, f32) -> Pos2, scale: f32) {
    let (light, shade) = theme::paint(wall);
    let dim = |colour: Color32| theme::at_night(colour, night);
    let edge = Stroke::new(scale, dim(INK));
    let face = |corners: &[(f32, f32)], fill: Color32| {
        let points = corners.iter().map(|&(x, y)| at(x, y)).collect();
        painter.add(Shape::convex_polygon(points, fill, edge));
    };
    face(&[(0.0, 90.0), (160.0, 10.0), (160.0, 130.0), (0.0, 210.0)], dim(light));
    face(&[(160.0, 10.0), (320.0, 90.0), (320.0, 210.0), (160.0, 130.0)], dim(shade));
    let floor = dim(Color32::from_rgb(232, 194, 150));
    face(&[(160.0, 130.0), (320.0, 210.0), (160.0, 290.0), (0.0, 210.0)], floor);
    let seam = Stroke::new(scale, dim(Color32::from_rgb(214, 170, 124)));
    for plank in 1..8 {
        let along = plank as f32 * 20.0;
        painter.line_segment([at(160.0 - along, 130.0 + along / 2.0), at(320.0 - along, 210.0 + along / 2.0)], seam);
    }
    let below = dim(Color32::from_rgb(190, 148, 108));
    face(&[(0.0, 210.0), (160.0, 290.0), (160.0, 295.0), (0.0, 215.0)], below);
    face(&[(160.0, 290.0), (320.0, 210.0), (320.0, 215.0), (160.0, 295.0)], below);
    painter.line_segment([pos2(at(160.0, 10.0).x, at(160.0, 10.0).y), at(160.0, 130.0)], edge);
}
