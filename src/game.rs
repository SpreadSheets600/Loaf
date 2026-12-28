//! Finished focus rounds earn coins, and coins buy cats and things for their room.

use crate::{
    art::{Sheet, Sprite},
    store::Data,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Slot {
    Cat,
    Window,
    Art,
    Shelf,
    Bed,
    Tower,
    Post,
    Plant,
    Bowl,
    Toy,
}

pub const SLOTS: [(Slot, &str); 10] = [
    (Slot::Cat, "Cats"),
    (Slot::Bed, "Beds"),
    (Slot::Window, "Windows"),
    (Slot::Art, "Pictures"),
    (Slot::Tower, "Cat towers"),
    (Slot::Post, "Scratching posts"),
    (Slot::Shelf, "Shelf"),
    (Slot::Plant, "Plants"),
    (Slot::Bowl, "Bowls"),
    (Slot::Toy, "Toys"),
];

impl Slot {
    fn key(self) -> &'static str {
        match self {
            Slot::Cat => "cat",
            Slot::Window => "window",
            Slot::Art => "art",
            Slot::Shelf => "shelf",
            Slot::Bed => "bed",
            Slot::Tower => "tower",
            Slot::Post => "post",
            Slot::Plant => "plant",
            Slot::Bowl => "bowl",
            Slot::Toy => "toy",
        }
    }

    /// A room is never without these.
    pub fn required(self) -> bool {
        matches!(self, Slot::Cat | Slot::Bed | Slot::Window)
    }
}

pub struct Item {
    pub id: &'static str,
    pub name: &'static str,
    pub slot: Slot,
    pub price: u32,
    pub sprite: Sprite,
}

const fn item(id: &'static str, name: &'static str, slot: Slot, price: u32, sheet: Sheet, at: [u16; 4]) -> Item {
    let [x, y, w, h] = at;
    Item { id, name, slot, price, sprite: Sprite { sheet, x, y, w, h } }
}

use Sheet::{Box as InBox, Dracula, Furniture, Mochi, Oreo, Pochi};

/// The first free item of a required slot is what a new room has.
#[rustfmt::skip]
pub const ITEMS: &[Item] = &[
    item("pochi", "Pochi", Slot::Cat, 0, Pochi, [0, 16, 64, 48]),
    item("mochi", "Mochi", Slot::Cat, 100, Mochi, [0, 0, 32, 32]),
    item("box", "Mochi in a box", Slot::Cat, 150, InBox, [0, 0, 32, 32]),
    item("dracula", "Count Mochi", Slot::Cat, 200, Dracula, [0, 0, 32, 32]),
    item("oreo", "Oreo", Slot::Cat, 300, Oreo, [0, 192, 33, 32]),

    item("bed-blue", "Blue bed", Slot::Bed, 0, Furniture, [202, 137, 110, 82]),
    item("bed-grey", "Grey bed", Slot::Bed, 60, Furniture, [329, 137, 110, 82]),
    item("bed-red", "Berry bed", Slot::Bed, 60, Furniture, [202, 235, 110, 82]),
    item("bed-green", "Moss bed", Slot::Bed, 60, Furniture, [329, 235, 110, 82]),

    item("window-cream", "Cream window", Slot::Window, 0, Furniture, [19, 0, 61, 95]),
    item("window-rose", "Cocoa window", Slot::Window, 40, Furniture, [115, 0, 61, 95]),
    item("window-grey", "Grey window", Slot::Window, 40, Furniture, [19, 96, 61, 95]),
    item("window-oak", "Oak window", Slot::Window, 40, Furniture, [115, 96, 61, 95]),

    item("art-blinds", "Blinds", Slot::Art, 40, Furniture, [12, 225, 41, 63]),
    item("art-peach", "Peach print", Slot::Art, 40, Furniture, [79, 225, 38, 62]),
    item("art-leaf", "Leaf poster", Slot::Art, 50, Furniture, [460, 194, 39, 89]),

    item("tower-peach", "Peach tower", Slot::Tower, 120, Furniture, [191, 16, 64, 110]),
    item("tower-olive", "Olive tower", Slot::Tower, 120, Furniture, [287, 15, 64, 110]),
    item("tower-blue", "Blue tower", Slot::Tower, 120, Furniture, [383, 15, 64, 110]),

    item("post-white", "Milk post", Slot::Post, 80, Furniture, [197, 331, 55, 77]),
    item("post-tan", "Biscuit post", Slot::Post, 80, Furniture, [197, 425, 55, 77]),

    item("shelf", "Three shelves", Slot::Shelf, 150, Furniture, [14, 288, 100, 128]),

    item("plant-small", "Little plant", Slot::Plant, 30, Furniture, [132, 225, 23, 29]),
    item("plant-big", "Rubber plant", Slot::Plant, 60, Furniture, [140, 298, 45, 108]),

    item("bowl-food", "Food bowl", Slot::Bowl, 25, Furniture, [266, 335, 43, 37]),
    item("bowl-water", "Water bowl", Slot::Bowl, 25, Furniture, [395, 335, 43, 37]),

    item("yarn-green", "Green yarn", Slot::Toy, 20, Furniture, [67, 453, 22, 20]),
    item("yarn-blue", "Blue yarn", Slot::Toy, 20, Furniture, [67, 486, 22, 20]),
    item("bow", "Bow tie", Slot::Toy, 20, Furniture, [132, 427, 24, 12]),
];

pub fn find(id: &str) -> Option<&'static Item> {
    ITEMS.iter().find(|item| item.id == id)
}

pub fn owns(data: &Data, item: &Item) -> bool {
    item.price == 0 || data.owned.contains(item.id)
}

/// What is in the room for a slot.
pub fn equipped(data: &Data, slot: Slot) -> Option<&'static Item> {
    let chosen = data.room.get(slot.key()).and_then(|id| find(id));
    let fits = chosen.filter(|item| item.slot == slot && owns(data, item));
    fits.or_else(|| ITEMS.iter().find(|item| slot.required() && item.slot == slot && item.price == 0))
}

/// Buys an item, puts an owned one in the room, or puts it away. False if it costs too much.
pub fn choose(data: &mut Data, item: &Item) -> bool {
    let here = equipped(data, item.slot).is_some_and(|other| other.id == item.id);
    if !owns(data, item) {
        let Some(left) = data.coins.checked_sub(item.price) else { return false };
        data.coins = left;
        data.owned.insert(item.id.to_owned());
    } else if here && !item.slot.required() {
        data.room.remove(item.slot.key());
        return true;
    }
    data.room.insert(item.slot.key().to_owned(), item.id.to_owned());
    true
}

/// A coin for every minute of a finished round.
pub fn reward(data: &mut Data, focus_ms: u64) {
    let earned = u32::try_from(focus_ms / 60_000).unwrap_or(u32::MAX);
    data.coins = data.coins.saturating_add(earned);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_room_has_a_cat_a_bed_and_a_window() {
        let data = Data::default();
        for (slot, _) in SLOTS {
            assert_eq!(equipped(&data, slot).is_some(), slot.required(), "{slot:?}");
        }
    }

    #[test]
    fn coins_buy_once_and_things_can_be_put_away() {
        let mut data = Data::default();
        let yarn = find("yarn-blue").unwrap();
        assert!(!choose(&mut data, yarn));
        reward(&mut data, 50 * 60_000);
        assert!(choose(&mut data, yarn));
        assert_eq!(data.coins, 30);
        assert_eq!(equipped(&data, Slot::Toy).unwrap().id, "yarn-blue");
        assert!(choose(&mut data, yarn));
        assert!(equipped(&data, Slot::Toy).is_none());
        assert!(choose(&mut data, yarn));
        assert_eq!(data.coins, 30);
    }

    #[test]
    fn a_cat_cannot_be_put_away_or_had_for_nothing() {
        let mut data = Data::default();
        assert!(choose(&mut data, find("pochi").unwrap()));
        assert_eq!(equipped(&data, Slot::Cat).unwrap().id, "pochi");
        data.room.insert("cat".into(), "oreo".into());
        assert_eq!(equipped(&data, Slot::Cat).unwrap().id, "pochi");
    }
}
