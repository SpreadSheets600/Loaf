//! What goes over a blocked site.

use eframe::egui::{self, Color32, Sense, Ui};

use super::App;
use crate::{
    art::{self, Act},
    game::{self, Slot},
    loaf::Loaf,
    theme::{self, CREAM},
    words,
};

pub fn show(app: &App, ui: &mut Ui, loaf: &Loaf, name: &str) {
    let (wall, _) = theme::paint(&loaf.store.data.settings.look.wall);
    let space = ui.max_rect();
    ui.painter().rect_filled(space, 0, theme::at_night(wall, true));
    let soft = Color32::from_rgb(208, 196, 214);
    ui.vertical_centered(|ui| {
        ui.add_space((space.height() / 2.0 - 190.0).max(12.0));
        ui.label(egui::RichText::new(format!("{name} can wait")).font(theme::title(52.0)).color(CREAM));
        if let Some(session) = &loaf.store.data.session {
            let until = words::time_of_day(crate::desk::minute_of_day(), session.left_ms);
            let words = format!("It opens again at {until}. Close it, or switch to another tab or window.");
            ui.label(egui::RichText::new(words).font(theme::text(17.0)).color(soft));
        }
        ui.add_space(16.0);
        if let Some(cat) = game::equipped(&loaf.store.data, Slot::Cat) {
            let sprite = art::cat(cat.id, Act::Cross, app.frame());
            let size = sprite.size() * 4.0 * art::cat_scale(cat.id);
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            app.art.fit(ui.painter(), sprite, rect, false);
        }
    });
}
