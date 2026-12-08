use std::{
    ffi::c_void,
    mem,
    sync::{
        OnceLock,
        atomic::{AtomicU8, AtomicUsize, Ordering},
    },
};

use crate::common::{
    layout::{self, Forward, Game},
    textures::Png,
};

use super::{art, names};

const WORD: usize = size_of::<usize>();
const CELL: usize = size_of::<i32>();
const ABILITIES: [i32; 2] = [42, 43];
const KEYS: [usize; 2] = [13, 14];
const ABILITY: usize = 2;
const ICON: usize = 3;
const NONE: u8 = 0;

type Card = unsafe extern "C" fn(usize, f32, f32, f32);
type CutBox = unsafe extern "C" fn(*mut c_void, usize, f32, f32, f32, f32, i32);

static ICONS: [Png; 2] = [Png::new(c"witch_talent.png", "the game's Witch icon is drawn on the talent card"), Png::new(c"eva_talent.png", "the game's Eva Angel icon is drawn on the talent card")];
static OPEN: OnceLock<Forward> = OnceLock::new();
static CARD: OnceLock<Card> = OnceLock::new();
static CUT_BOX: OnceLock<CutBox> = OnceLock::new();
static DRAWING: AtomicU8 = AtomicU8::new(NONE);
static SHEET: AtomicUsize = AtomicUsize::new(0);

#[derive(Clone, Copy)]
struct Borrowed {
    cells: usize,
    saved: [i32; 2],
}

pub(super) fn install(game: &Game) -> bool {
    let at = &game.at.talents;
    let open = layout::hook(game, &at.open, open as Forward as usize).is_some_and(|trampoline| OPEN.set(unsafe { mem::transmute::<usize, Forward>(trampoline) }).is_ok());
    let card = layout::hook(game, &at.card, card as Card as usize).is_some_and(|trampoline| CARD.set(unsafe { mem::transmute::<usize, Card>(trampoline) }).is_ok());
    let cut_box = layout::hook(game, &at.cut_box, cut_box as CutBox as usize).is_some_and(|trampoline| CUT_BOX.set(unsafe { mem::transmute::<usize, CutBox>(trampoline) }).is_ok());

    open && card && cut_box
}

fn word(at: usize) -> usize {
    unsafe { (at as *const usize).read() }
}

fn rows(game: &Game) -> impl Iterator<Item = (usize, usize)> {
    let (begin, end) = (word(game.abilities), word(game.abilities + WORD));
    let count = if begin != 0 && end > begin { (end - begin) / (3 * WORD) } else { 0 };

    (0..count).map(move |row| (word(begin + row * 3 * WORD), word(begin + row * 3 * WORD + WORD)))
}

fn cell((cells, end): (usize, usize), column: usize) -> Option<i32> {
    let at = cells + column * CELL;
    (cells != 0 && at + CELL <= end).then(|| unsafe { (at as *const i32).read() })
}

fn borrow(game: &Game) -> [Option<Borrowed>; 2] {
    let mut borrowed: [Option<Borrowed>; 2] = [None; 2];

    for (slot, &ability) in ABILITIES.iter().enumerate() {
        if rows(game).any(|row| cell(row, ABILITY) == Some(ability)) {
            continue;
        }

        let Some(icon) = art::trait_cut(game, KEYS[slot]) else {
            continue;
        };

        let taken = |cells: usize| borrowed.iter().flatten().any(|lent| lent.cells == cells);
        let free = rows(game).find(|&row| cell(row, ABILITY) == Some(0) && cell(row, ICON).is_some() && !taken(row.0));

        if let Some(row) = free {
            let at = row.0 + ABILITY * CELL;
            let saved = unsafe { (at as *const [i32; 2]).read() };
            unsafe { (at as *mut [i32; 2]).write([ability, icon]) };
            borrowed[slot] = Some(Borrowed { cells: row.0, saved });
        }
    }

    borrowed
}

unsafe extern "C" fn open(window: usize, b: usize, c: usize, d: usize, e: usize, f: usize) -> u64 {
    let Some(&original) = OPEN.get() else {
        return 0;
    };

    let borrowed = layout::game().map_or([None; 2], |game| {
        names::popups(game);
        borrow(game)
    });
    let result = unsafe { original(window, b, c, d, e, f) };

    for lent in borrowed.iter().flatten() {
        unsafe { ((lent.cells + ABILITY * CELL) as *mut [i32; 2]).write(lent.saved) };
    }

    result
}

unsafe extern "C" fn card(entry: usize, x: f32, y: f32, scale: f32) {
    let Some(&original) = CARD.get() else {
        return;
    };

    let slot = layout::game().and_then(|game| {
        let ability = unsafe { ((entry + game.at.talents.ability) as *const i32).read() };
        let slot = ABILITIES.iter().position(|&known| known == ability)?;
        SHEET.store(word(entry + game.at.talents.sheet), Ordering::Relaxed);
        Some(slot)
    });

    let Some(slot) = slot else {
        return unsafe { original(entry, x, y, scale) };
    };

    DRAWING.store(u8::try_from(slot + 1).unwrap_or(NONE), Ordering::Release);
    unsafe { original(entry, x, y, scale) };
    DRAWING.store(NONE, Ordering::Release);
}


unsafe extern "C" fn cut_box(dc: *mut c_void, sheet: usize, x: f32, y: f32, width: f32, height: f32, cut: i32) {
    let Some(&original) = CUT_BOX.get() else {
        return;
    };

    let drawing = DRAWING.load(Ordering::Acquire);
    if drawing == NONE {
        return unsafe { original(dc, sheet, x, y, width, height, cut) };
    }

    if sheet == 0 {
        return;
    }

    let slot = usize::from(drawing - 1);
    let texture = layout::game().filter(|game| sheet == SHEET.load(Ordering::Relaxed) && art::trait_cut(game, KEYS[slot]) == Some(cut)).and_then(|game| ICONS[slot].get(game).map(|texture| (game, texture as *const c_void)));

    match texture {
        Some((game, texture)) => unsafe { (game.surface)(dc, texture, x.round() as i32, y.round() as i32, width.round() as i32, height.round() as i32) },
        None => unsafe { original(dc, sheet, x, y, width, height, cut) },
    }
}
