//! The widget is the root window. The room and the cover are windows it opens.

mod cover;
mod panel;
mod room;
mod sill;

use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use eframe::egui::{self, ViewportBuilder, ViewportCommand, ViewportId, vec2};

use crate::{
    art::{Act, Art},
    desk,
    loaf::{Loaf, Moment},
    session::Phase,
    sound, theme,
    watch::{COVER, WIDGET},
    words,
};

pub const WIDGET_SIZE: egui::Vec2 = vec2(264.0, 300.0);
const FRAMES_PER_SECOND: f64 = 8.0;
const PETTED_SECONDS: f64 = 2.0;

pub struct App {
    shared: Arc<Mutex<Loaf>>,
    art: Art,
    /// The widget's window, once it has been put in its place.
    window: Option<desk::Handle>,
    room_open: bool,
    tab: panel::Tab,
    now: f64,
    petted: Option<f64>,
    held_since: Option<f64>,
    strayed: String,
    finished: String,
    subject: Option<String>,
    add_app: String,
    add_site: String,
    still: bool,
}

impl App {
    pub fn new(ctx: &egui::Context, shared: Arc<Mutex<Loaf>>) -> Self {
        theme::install(ctx);
        let room_open = shared.lock().unwrap().store.data.session.is_none();
        Self {
            shared,
            art: Art::load(ctx),
            window: None,
            room_open,
            tab: panel::Tab::Focus,
            now: 0.0,
            petted: None,
            held_since: None,
            strayed: String::new(),
            finished: String::new(),
            subject: None,
            add_app: String::new(),
            add_site: String::new(),
            still: desk::still(),
        }
    }

    fn frame(&self) -> u64 {
        if self.still { 0 } else { (self.now * FRAMES_PER_SECOND) as u64 }
    }

    fn open_room(&mut self, ctx: &egui::Context) {
        self.room_open = true;
        ctx.send_viewport_cmd_to(room_id(), ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd_to(room_id(), ViewportCommand::Focus);
    }

    /// What the cat is up to.
    fn act(&self, loaf: &Loaf) -> Act {
        let phase = loaf.store.data.session.as_ref().map(|session| session.phase);
        let petted = self.petted.is_some_and(|since| self.now - since < PETTED_SECONDS);
        match phase {
            _ if loaf.is_upset() => Act::Cross,
            Some(Phase::Focus) => Act::Sleep,
            _ if petted => Act::Play,
            // In a break it wanders, pounces and sits down again.
            Some(Phase::Break) if !self.still => match self.now as u64 % 12 {
                0..6 => Act::Walk,
                6..9 => Act::Play,
                _ => Act::Sit,
            },
            _ => Act::Sit,
        }
    }

    fn hear(&mut self, loaf: &mut Loaf) {
        for moment in std::mem::take(&mut loaf.moments) {
            if loaf.store.data.settings.sounds {
                sound::play(&moment);
            }
            match moment {
                Moment::Stray { name } => self.strayed = name,
                Moment::Focus => self.finished.clear(),
                Moment::Done => {
                    let today = loaf.store.data.days.get(&desk::today());
                    let worked = today.map_or(0, |day| day.focus_ms);
                    self.finished = format!("{} today, well done", words::duration(worked));
                }
                Moment::Break => {}
            }
        }
    }

    fn place(&mut self, loaf: &mut Loaf) {
        match self.window {
            Some(window) => loaf.store.data.place = desk::place_of(window).or(loaf.store.data.place),
            // Windows moves the widget while it is made, so it is put in its place afterwards.
            None => {
                self.window = desk::own_window(WIDGET);
                if let Some(window) = self.window {
                    desk::settle(window, loaf.store.data.place);
                }
            }
        }
    }
}

fn room_id() -> ViewportId {
    ViewportId::from_hash_of("room")
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        ctx.request_repaint_after(Duration::from_secs_f64(1.0 / FRAMES_PER_SECOND));
        self.now = ctx.input(|input| input.time);

        let shared = Arc::clone(&self.shared);
        let mut loaf = shared.lock().unwrap();
        self.hear(&mut loaf);
        self.place(&mut loaf);
        if desk::summoned() {
            self.open_room(&ctx);
        }
        if ctx.input(|input| input.viewport().close_requested()) && loaf.store.data.session.is_some() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
        }

        sill::show(self, ui, &mut loaf);

        if self.room_open {
            let builder = ViewportBuilder::default()
                .with_title("Loaf room")
                .with_inner_size([1040.0, 620.0])
                .with_min_inner_size([760.0, 540.0])
                .with_icon(crate::art::icon());
            ctx.show_viewport_immediate(room_id(), builder, |ui, _| {
                if ui.input(|input| input.viewport().close_requested()) {
                    self.room_open = false;
                }
                room::show(self, ui, &mut loaf);
            });
        }

        if let Some(name) = loaf.covering.clone() {
            // Made off the screen. The watcher moves it over what it covers.
            let builder = ViewportBuilder::default()
                .with_title(COVER)
                .with_position([-20_000.0, -20_000.0])
                .with_inner_size([400.0, 300.0])
                .with_decorations(false)
                .with_resizable(false)
                .with_active(false)
                .with_taskbar(false)
                .with_always_on_top();
            ctx.show_viewport_immediate(ViewportId::from_hash_of("cover"), builder, |ui, _| {
                if ui.input(|input| input.viewport().close_requested()) {
                    ui.send_viewport_cmd(ViewportCommand::CancelClose);
                }
                cover::show(self, ui, &loaf, &name);
            });
        }
    }

    fn on_exit(&mut self) {
        self.shared.lock().unwrap().save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{session::Session, store::Store};

    /// Draws every screen without a window, in every phase, so that none of them panics.
    #[test]
    fn every_screen_draws() {
        let path = std::env::temp_dir().join(format!("loaf-screens-{}/loaf.json", std::process::id()));
        let shared = Arc::new(Mutex::new(Loaf::new(Store::open(path).unwrap())));
        let ctx = egui::Context::default();
        let mut app = App::new(&ctx, Arc::clone(&shared));
        let mut session = Session::new("Maths".into(), 60_000, 30_000, 2);
        for phase in [None, Some(Phase::Focus), Some(Phase::Break)] {
            let mut loaf = shared.lock().unwrap();
            loaf.store.data.session = phase.map(|phase| {
                session.phase = phase;
                session.clone()
            });
            for tab in panel::TABS {
                app.tab = tab.0;
                let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                    sill::show(&mut app, ui, &mut loaf);
                    room::show(&mut app, ui, &mut loaf);
                    cover::show(&app, ui, &loaf, "YouTube");
                });
                output.textures_delta.clear();
            }
        }
    }
}
