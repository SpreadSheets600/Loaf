//! The pixel art: Oreo by Aichan_owo, the other cats, furniture and buttons by ToffeeCraft.

use std::io::Cursor;

use eframe::egui::{self, Color32, Painter, Pos2, Rect, TextureHandle, TextureOptions, Vec2, pos2, vec2};

#[derive(Clone, Copy, Debug)]
pub enum Sheet {
    Oreo,
    Pochi,
    Mochi,
    Box,
    Dracula,
    Furniture,
    Ui,
}

/// In the order of `Sheet`.
const FILES: [&[u8]; 7] = [
    include_bytes!("../assets/oreo.png"),
    include_bytes!("../assets/pochi.png"),
    include_bytes!("../assets/mochi.png"),
    include_bytes!("../assets/box.png"),
    include_bytes!("../assets/dracula.png"),
    include_bytes!("../assets/furniture.png"),
    include_bytes!("../assets/ui.png"),
];

#[derive(Clone, Copy, Debug)]
pub struct Sprite {
    pub sheet: Sheet,
    pub x: u16,
    pub y: u16,
    pub w: u16,
    pub h: u16,
}

impl Sprite {
    pub fn size(self) -> Vec2 {
        vec2(f32::from(self.w), f32::from(self.h))
    }
}

const fn ui(x: u16, y: u16, w: u16, h: u16) -> Sprite {
    Sprite { sheet: Sheet::Ui, x, y, w, h }
}

pub const PLUS: Sprite = ui(193, 81, 14, 14);
pub const CLOSE: Sprite = ui(193, 97, 14, 14);
pub const MINUS: Sprite = ui(225, 97, 14, 14);
pub const COIN: Sprite = ui(225, 113, 14, 14);
pub const PAW: Sprite = ui(65, 33, 15, 14);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Sit,
    Sleep,
    Cross,
    Play,
    Walk,
}

/// One frame of a cat. A cat without art for an act sits instead.
pub fn cat(id: &str, act: Act, frame: u64) -> Sprite {
    let (sheet, [x, y, w, h], frames) = match (id, act) {
        ("mochi", _) => (Sheet::Mochi, [0, 0, 32, 32], 10),
        ("box", _) => (Sheet::Box, [0, 0, 32, 32], 4),
        ("dracula", _) => (Sheet::Dracula, [0, 0, 32, 32], 6),
        ("oreo", Act::Sit) => (Sheet::Oreo, [0, 192, 33, 32], 5),
        ("oreo", Act::Sleep) => (Sheet::Oreo, [0, 128, 33, 32], 5),
        ("oreo", Act::Cross) => (Sheet::Oreo, [0, 480, 33, 32], 6),
        ("oreo", Act::Play) => (Sheet::Oreo, [0, 416, 33, 32], 7),
        ("oreo", Act::Walk) => (Sheet::Oreo, [0, 256, 33, 32], 8),
        (_, Act::Sit | Act::Walk) => (Sheet::Pochi, [0, 16, 64, 48], 4),
        (_, Act::Cross | Act::Play) => (Sheet::Pochi, [0, 80, 64, 48], 2),
        (_, Act::Sleep) => (Sheet::Pochi, [0, 136, 64, 56], 4),
    };
    // Sleeping and sitting breathe at half the pace.
    let frame = if matches!(act, Act::Sit | Act::Sleep) { frame / 3 } else { frame };
    let x = x + w * (frame % frames) as u16;
    Sprite { sheet, x, y, w, h }
}

/// Pochi is drawn twice as fine as the other cats.
pub fn cat_scale(id: &str) -> f32 {
    if matches!(id, "mochi" | "box" | "dracula" | "oreo") { 2.0 } else { 1.0 }
}

struct Picture {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

fn decode(file: &[u8]) -> Picture {
    let mut decoder = png::Decoder::new(Cursor::new(file));
    decoder.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().expect("the art is built in");
    let mut rgba = vec![0; reader.output_buffer_size().expect("the art is small")];
    let info = reader.next_frame(&mut rgba).expect("the art is built in");
    assert_eq!(info.color_type, png::ColorType::Rgba, "the art is in colour");
    Picture { width: info.width, height: info.height, rgba }
}

/// A sleeping Pochi's face, for the taskbar.
pub fn icon() -> egui::IconData {
    let sheet = decode(FILES[Sheet::Pochi as usize]);
    let (left, top, side) = (6, 16, 48);
    let rgba = (top..top + side)
        .flat_map(|y| {
            let start = (y * sheet.width + left) as usize * 4;
            sheet.rgba[start..start + side as usize * 4].to_vec()
        })
        .collect();
    egui::IconData { rgba, width: side, height: side }
}

pub struct Art {
    sheets: Vec<TextureHandle>,
}

impl Art {
    pub fn load(ctx: &egui::Context) -> Self {
        let sheets = FILES
            .iter()
            .enumerate()
            .map(|(index, file)| {
                let picture = decode(file);
                let size = [picture.width as usize, picture.height as usize];
                let image = egui::ColorImage::from_rgba_unmultiplied(size, &picture.rgba);
                ctx.load_texture(format!("sheet-{index}"), image, TextureOptions::NEAREST)
            })
            .collect();
        Self { sheets }
    }

    /// Paints a sprite with its top left corner at a place, each of its pixels `scale` wide.
    pub fn paint(&self, painter: &Painter, sprite: Sprite, at: Pos2, scale: f32) {
        self.fit(painter, sprite, Rect::from_min_size(at, sprite.size() * scale), false);
    }

    pub fn fit(&self, painter: &Painter, sprite: Sprite, rect: Rect, mirrored: bool) {
        let sheet = &self.sheets[sprite.sheet as usize];
        let size = sheet.resolution_vec2();
        let mut uv =
            Rect::from_min_size(pos2(f32::from(sprite.x) / size.x, f32::from(sprite.y) / size.y), sprite.size() / size);
        if mirrored {
            std::mem::swap(&mut uv.min.x, &mut uv.max.x);
        }
        painter.image(sheet.id(), rect, uv, Color32::WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{ITEMS, Slot};

    #[test]
    fn every_sprite_lies_on_its_sheet() {
        let sheets: Vec<Picture> = FILES.iter().map(|file| decode(file)).collect();
        let mut sprites = vec![PLUS, CLOSE, MINUS, COIN, PAW];
        sprites.extend(ITEMS.iter().map(|item| item.sprite));
        for item in ITEMS.iter().filter(|item| item.slot == Slot::Cat) {
            for act in [Act::Sit, Act::Sleep, Act::Cross, Act::Play, Act::Walk] {
                sprites.extend((0..60).map(|frame| cat(item.id, act, frame)));
            }
        }
        for sprite in sprites {
            let sheet = &sheets[sprite.sheet as usize];
            assert!(u32::from(sprite.x + sprite.w) <= sheet.width, "{sprite:?}");
            assert!(u32::from(sprite.y + sprite.h) <= sheet.height, "{sprite:?}");
        }
        assert_eq!(icon().rgba.len(), 48 * 48 * 4);
    }
}
