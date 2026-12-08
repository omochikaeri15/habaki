use std::{mem, sync::OnceLock};

use crate::common::{
    layout::{self, Forward, Game},
    order::{self, ADDED, Splice},
    textures::Png,
    tree,
};

const WORD: usize = size_of::<usize>();
const BASE: [i32; 2] = [171, 54];
const LABEL: [i32; 2] = [138, 37];
const SWAPS: usize = 4;

static ON: [Png; 2] = [Png::new(c"witch_filter_on.png", "Witch is left out of the cat filter"), Png::new(c"eva_filter_on.png", "Eva Angel is left out of the cat filter")];
static LABELS: [Png; 2] = [Png::new(c"witch_filter_label.png", "Witch is left out of the cat filter"), Png::new(c"eva_filter_label.png", "Eva Angel is left out of the cat filter")];
static OPEN: OnceLock<Forward> = OnceLock::new();
static DRAW: OnceLock<Forward> = OnceLock::new();
static CLEAR: OnceLock<Forward> = OnceLock::new();

#[derive(Clone, Copy)]
struct Saved {
    sprite: usize,
    texture: usize,
    rect: [i32; 4],
    size: [i32; 2],
}

pub(super) fn install(game: &Game) -> bool {
    let filter = &game.at.filter;
    let hooks = [(&filter.open, open as Forward, &OPEN), (&filter.draw, draw as Forward, &DRAW), (&filter.clear, clear as Forward, &CLEAR)];

    hooks.into_iter().all(|(head, target, original)| layout::hook(game, head, target as usize).is_some_and(|trampoline| original.set(unsafe { mem::transmute::<usize, Forward>(trampoline) }).is_ok()))
}

fn word(at: usize) -> usize {
    unsafe { (at as *const usize).read() }
}

fn read<T: Copy>(at: usize) -> T {
    unsafe { (at as *const T).read() }
}

fn write<T: Copy>(at: usize, value: T) {
    unsafe { (at as *mut T).write(value) };
}

fn spliced(game: &Game) -> Option<Splice> {
    let mut keys = [0; 2];
    let mut count = 0;

    for (slot, &key) in ADDED.iter().enumerate() {
        if LABELS[slot].get(game).is_some() && ON[slot].get(game).is_some() {
            keys[count] = key;
            count += 1;
        }
    }

    (count > 0).then(|| order::splice(game, &keys[..count])).flatten()
}

fn forward(store: &OnceLock<Forward>, menu: usize, b: usize, c: usize, d: usize, e: usize, f: usize) -> u64 {
    let Some(&original) = store.get() else {
        return 0;
    };

    let splice = layout::game().and_then(spliced);
    let result = unsafe { original(menu, b, c, d, e, f) };
    drop(splice);
    result
}

unsafe extern "C" fn open(menu: usize, b: usize, c: usize, d: usize, e: usize, f: usize) -> u64 {
    forward(&OPEN, menu, b, c, d, e, f)
}

unsafe extern "C" fn clear(closure: usize, b: usize, c: usize, d: usize, e: usize, f: usize) -> u64 {
    forward(&CLEAR, closure, b, c, d, e, f)
}

fn slot(game: &Game, button: usize, menu: usize) -> Option<usize> {
    let at = &game.at.filter.button;
    let function = button + at.function;

    if button == 0 || word(function) != game.callback || word(button + at.functor) != function || word(button + at.menu) != menu {
        return None;
    }

    let key = read::<i32>(button + at.key);
    ADDED.iter().position(|&added| added == key)
}

fn label(game: &Game, sprite: usize) -> Option<usize> {
    let children = sprite + game.at.filter.sprite.children;
    let (begin, end) = (word(children), word(children + WORD));

    (begin != 0 && begin < end).then(|| word(begin)).filter(|&label| label != 0)
}

fn swap(game: &Game, sprite: usize, png: &Png, size: [i32; 2]) -> Option<Saved> {
    let texture = png.get(game)?;
    let filter = &game.at.filter;
    let at = &filter.sprite;

    let saved = Saved { sprite, texture: word(sprite + at.texture), rect: read(sprite + at.rect), size: read(sprite + at.size) };
    let extent = [read::<i32>(texture + filter.width), read::<i32>(texture + filter.height)];

    write(sprite + at.texture, texture);
    write(sprite + at.rect, [0, 0, extent[0], extent[1]]);
    write(sprite + at.size, size);
    Some(saved)
}

fn restore(game: &Game, saved: &Saved) {
    let at = &game.at.filter.sprite;

    write(saved.sprite + at.texture, saved.texture);
    write(saved.sprite + at.rect, saved.rect);
    write(saved.sprite + at.size, saved.size);
}

fn swaps(game: &Game, menu: usize) -> [Option<Saved>; SWAPS] {
    let mut saved = [None; SWAPS];
    let mut next = 0;
    let mut keep = |swap: Option<Saved>| {
        if let Some(swap) = swap
            && next < SWAPS
        {
            saved[next] = Some(swap);
            next += 1;
        }
    };

    tree::values(game.buttons, |button| {
        let Some(slot) = slot(game, button, menu) else {
            return;
        };

        let base = word(button + game.at.filter.button.sprite);
        if base == 0 {
            return;
        }

        keep(label(game, base).and_then(|label| swap(game, label, &LABELS[slot], LABEL)));
        if tree::get(menu + game.at.filter.live, ADDED[slot]) == Some(true) {
            keep(swap(game, base, &ON[slot], BASE));
        }
    });

    saved
}

unsafe extern "C" fn draw(menu: usize, b: usize, c: usize, d: usize, e: usize, f: usize) -> u64 {
    let Some(&original) = DRAW.get() else {
        return 0;
    };

    let Some(game) = layout::game() else {
        return unsafe { original(menu, b, c, d, e, f) };
    };

    let saved = swaps(game, menu);
    let result = unsafe { original(menu, b, c, d, e, f) };
    saved.iter().rev().flatten().for_each(|swap| restore(game, swap));
    result
}
