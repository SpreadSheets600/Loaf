//! The pixel art, all by ToffeeCraft: Mochi in three coats, the furniture and the buttons.

use std::io::Cursor;

use eframe::egui::{self, Color32, Painter, Pos2, Rect, TextureHandle, TextureOptions, Vec2, pos2, vec2};

#[derive(Clone, Copy, Debug)]
pub enum Sheet {
    Ginger,
    GingerBox,
    White,
    WhiteBox,
    Black,
    BlackBox,
    Furniture,
    Ui,
}

/// The colours that replace Mochi's own as the art is loaded.
#[derive(Clone, Copy)]
struct Coat {
    light: [u8; 3],
    fur: [u8; 3],
    stripes: [u8; 3],
    eyes: [u8; 3],
}

const GINGER: Coat = Coat { light: [253, 227, 189], fur: [244, 160, 76], stripes: [210, 116, 42], eyes: [0, 0, 0] };
const WHITE: Coat = Coat { light: [255, 255, 255], fur: [246, 245, 250], stripes: [214, 211, 226], eyes: [0, 0, 0] };
const BLACK: Coat = Coat { light: [84, 78, 92], fur: [67, 61, 75], stripes: [50, 45, 57], eyes: [247, 211, 92] };

const MOCHI: &[u8] = include_bytes!("../assets/mochi.png");
const BOX: &[u8] = include_bytes!("../assets/box.png");

/// In the order of `Sheet`.
const FILES: [(&[u8], Option<Coat>); 8] = [
    (MOCHI, Some(GINGER)),
    (BOX, Some(GINGER)),
    (MOCHI, Some(WHITE)),
    (BOX, Some(WHITE)),
    (MOCHI, Some(BLACK)),
    (BOX, Some(BLACK)),
    (include_bytes!("../assets/furniture.png"), None),
    (include_bytes!("../assets/ui.png"), None),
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
}

/// One frame of a cat. It dozes and plays in its box; there is no art of its own for being cross.
pub fn cat(id: &str, act: Act, frame: u64) -> Sprite {
    let (sitting, boxed) = match id {
        "white" => (Sheet::White, Sheet::WhiteBox),
        "black" => (Sheet::Black, Sheet::BlackBox),
        _ => (Sheet::Ginger, Sheet::GingerBox),
    };
    let (sheet, frames) = match act {
        Act::Sit | Act::Cross => (sitting, 10),
        Act::Sleep | Act::Play => (boxed, 4),
    };
    // Sleeping and sitting breathe at half the pace.
    let frame = if matches!(act, Act::Sit | Act::Sleep) { frame / 3 } else { frame };
    Sprite { sheet, x: 32 * (frame % frames) as u16, y: 0, w: 32, h: 32 }
}

/// Screen points to a pixel of a cat in the room; the cats are drawn smaller than the furniture.
pub const CAT_SCALE: f32 = 2.0;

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

fn recolour(rgba: &mut [u8], coat: Coat) {
    for pixel in rgba.as_chunks_mut::<4>().0 {
        // Fur is warm and pale. Cheeks, outline and the box have less blue or less green.
        let colour = match (pixel[0], pixel[1], pixel[2]) {
            (0, 0, 0) => coat.eyes,
            (200.., 230.., 140..) => coat.light,
            (200.., 195.., 140..) => coat.fur,
            (200.., 160.., 140..) => coat.stripes,
            _ => continue,
        };
        pixel[..3].copy_from_slice(&colour);
    }
}

fn load((file, coat): (&[u8], Option<Coat>)) -> Picture {
    let mut picture = decode(file);
    if let Some(coat) = coat {
        recolour(&mut picture.rgba, coat);
    }
    picture
}

/// The ginger cat, for the taskbar.
pub fn icon() -> egui::IconData {
    let sheet = load(FILES[Sheet::Ginger as usize]);
    let side = 32;
    let rgba = (0..side)
        .flat_map(|y| {
            let start = (y * sheet.width) as usize * 4;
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
            .into_iter()
            .enumerate()
            .map(|(index, file)| {
                let picture = load(file);
                let size = [picture.width as usize, picture.height as usize];
                let image = egui::ColorImage::from_rgba_unmultiplied(size, &picture.rgba);
                ctx.load_texture(format!("sheet-{index}"), image, TextureOptions::NEAREST)
            })
            .collect();
        Self { sheets }
    }

    /// Paints a sprite with its top left corner at a place, each of its pixels `scale` wide.
    pub fn paint(&self, painter: &Painter, sprite: Sprite, at: Pos2, scale: f32) {
        self.fit(painter, sprite, Rect::from_min_size(at, sprite.size() * scale));
    }

    pub fn fit(&self, painter: &Painter, sprite: Sprite, rect: Rect) {
        let sheet = &self.sheets[sprite.sheet as usize];
        let size = sheet.resolution_vec2();
        let uv =
            Rect::from_min_size(pos2(f32::from(sprite.x) / size.x, f32::from(sprite.y) / size.y), sprite.size() / size);
        painter.image(sheet.id(), rect, uv, Color32::WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{ITEMS, Slot};

    #[test]
    fn every_sprite_lies_on_its_sheet() {
        let sheets: Vec<Picture> = FILES.into_iter().map(load).collect();
        let mut sprites = vec![PLUS, CLOSE, MINUS, COIN, PAW];
        sprites.extend(ITEMS.iter().map(|item| item.sprite));
        for item in ITEMS.iter().filter(|item| item.slot == Slot::Cat) {
            for act in [Act::Sit, Act::Sleep, Act::Cross, Act::Play] {
                sprites.extend((0..60).map(|frame| cat(item.id, act, frame)));
            }
        }
        for sprite in sprites {
            let sheet = &sheets[sprite.sheet as usize];
            assert!(u32::from(sprite.x + sprite.w) <= sheet.width, "{sprite:?}");
            assert!(u32::from(sprite.y + sprite.h) <= sheet.height, "{sprite:?}");
        }
        assert_eq!(icon().rgba.len(), 32 * 32 * 4);
    }

    /// Each coat replaces the fur in both sheets, and leaves the cheeks and the cardboard alone.
    #[test]
    fn mochi_changes_coat() {
        let colours = |picture: &Picture| {
            picture.rgba.as_chunks::<4>().0.iter().map(|p| [p[0], p[1], p[2]]).collect::<std::collections::HashSet<_>>()
        };
        for (file, kept) in [(MOCHI, [235, 148, 134]), (BOX, [227, 162, 102])] {
            for coat in [GINGER, WHITE, BLACK] {
                let worn = colours(&load((file, Some(coat))));
                assert!(worn.contains(&coat.fur) && worn.contains(&kept));
                assert!(!worn.contains(&[253, 213, 181]), "Mochi's own fur");
            }
        }
    }
}
