use std::{
    ffi::{CStr, c_void},
    mem,
    sync::{
        OnceLock,
        atomic::{AtomicU8, AtomicUsize, Ordering},
    },
};

use proxy::log;

use crate::common::{
    layout::{self, Game},
    strings::Text,
};

const FILES: [&CStr; 2] = [c"witch_s.png", c"eva_s.png"];
const KEYS: [usize; 2] = [13, 14];
const MASKS: [i32; 2] = [0x200, 0x400];
const FILTER: i32 = 0x2601;
const ICON: i32 = 41;
const FRAME: i32 = 43;
const FRAME_CUT: i32 = 0x10f;
const UNTRIED: usize = 0;
const MISSING: usize = 1;
const NONE: u8 = 0;
pub(super) const PANEL: u8 = 1;
pub(super) const GUIDE: u8 = 2;
const WORD: usize = size_of::<usize>();
const CUT: usize = 1;

type Cut = unsafe extern "C" fn(*mut c_void, *const c_void, i32, i32, i32);
type CutScaled = unsafe extern "C" fn(*mut c_void, *const c_void, i32, i32, i32, i32, i32);

#[derive(Clone, Copy)]
pub(super) struct Marks {
    lit: [bool; 2],
    talented: [bool; 2],
}

static ROW: AtomicU8 = AtomicU8::new(NONE);
static MARKS: AtomicU8 = AtomicU8::new(0);
static TEXTURES: [AtomicUsize; 2] = [AtomicUsize::new(UNTRIED), AtomicUsize::new(UNTRIED)];
static CUT_ORIGINAL: OnceLock<Cut> = OnceLock::new();
static SCALED_ORIGINAL: OnceLock<CutScaled> = OnceLock::new();

pub(super) fn install(game: &Game) -> bool {
    let cut = layout::hook(game, &game.at.cut, cut as Cut as usize).is_some_and(|trampoline| CUT_ORIGINAL.set(unsafe { mem::transmute::<usize, Cut>(trampoline) }).is_ok());
    let scaled = layout::hook(game, &game.at.cut_scaled, cut_scaled as CutScaled as usize).is_some_and(|trampoline| SCALED_ORIGINAL.set(unsafe { mem::transmute::<usize, CutScaled>(trampoline) }).is_ok());

    cut && scaled
}

pub(super) fn marks(game: &Game, unit: i32, form: i32, lit: [bool; 2]) -> Marks {
    Marks { lit, talented: MASKS.map(|mask| unsafe { (game.talent)(0, unit, form, mask) } != 0) }
}

pub(super) fn during<T>(row: u8, marks: Marks, work: impl FnOnce() -> T) -> T {
    let bits = (0..2).fold(0, |bits, slot| bits | u8::from(marks.lit[slot]) << slot | u8::from(marks.talented[slot]) << (slot + 2));

    MARKS.store(bits, Ordering::Relaxed);
    ROW.store(row, Ordering::Release);
    let result = work();
    ROW.store(NONE, Ordering::Release);
    result
}

fn slot(game: &Game, row: u8, cut: i32) -> Option<usize> {
    if ROW.load(Ordering::Acquire) != row {
        return None;
    }

    KEYS.iter().position(|&key| table_cut(game, key) == Some(cut))
}

fn table_cut(game: &Game, key: usize) -> Option<i32> {
    let (begin, end) = unsafe { ((game.table as *const usize).read(), ((game.table + WORD) as *const usize).read()) };
    let row = begin.checked_add(key * 3 * WORD).filter(|&row| row < end)?;
    let (cells, cells_end) = unsafe { ((row as *const usize).read(), ((row + WORD) as *const usize).read()) };
    let cell = cells + CUT * size_of::<i32>();

    (cells != 0 && cell + size_of::<i32>() <= cells_end).then(|| unsafe { (cell as *const i32).read() })
}

fn framed(slot: usize) -> bool {
    let bits = MARKS.load(Ordering::Relaxed);
    bits & (1 << slot) != 0 && bits & (1 << (slot + 2)) != 0
}

fn texture(game: &Game, slot: usize) -> Option<*const c_void> {
    match TEXTURES[slot].load(Ordering::Acquire) {
        MISSING => None,
        UNTRIED => {
            let loaded = load(game, slot);
            TEXTURES[slot].store(loaded.map_or(MISSING, |texture| texture as usize), Ordering::Release);
            loaded
        }
        texture => Some(texture as *const c_void),
    }
}

fn load(game: &Game, slot: usize) -> Option<*const c_void> {
    if unsafe { (game.guard as *const u8).read() } & 1 == 0 {
        return None;
    }

    let (name, imgcut) = (Text::borrowed(FILES[slot]), Text::EMPTY);
    let texture = unsafe { (game.load)(game.cache, &raw const name, &raw const imgcut, FILTER) }.0[0];

    if texture == 0 {
        log::info(&format!("insight: no {} among the mod's files; the game's own icon is drawn", FILES[slot].to_string_lossy()));
        return None;
    }

    log::info(&format!("insight: {} replaces the game's icon", FILES[slot].to_string_lossy()));
    Some(texture as *const c_void)
}

unsafe extern "C" fn cut(dc: *mut c_void, sheet: *const c_void, x: i32, y: i32, cut: i32) {
    let Some(&original) = CUT_ORIGINAL.get() else {
        return;
    };

    let Some((game, slot)) = layout::game().and_then(|game| slot(game, PANEL, cut).map(|slot| (game, slot))) else {
        return unsafe { original(dc, sheet, x, y, cut) };
    };

    match texture(game, slot) {
        Some(texture) => unsafe { (game.surface)(dc, texture, x, y, ICON, ICON) },
        None => unsafe { original(dc, sheet, x, y, cut) },
    }

    if framed(slot) {
        unsafe { original(dc, sheet, x, y, FRAME_CUT) };
    }
}

unsafe extern "C" fn cut_scaled(dc: *mut c_void, sheet: *const c_void, x: i32, y: i32, width: i32, height: i32, cut: i32) {
    let Some(&original) = SCALED_ORIGINAL.get() else {
        return;
    };

    let Some((game, slot)) = layout::game().and_then(|game| slot(game, GUIDE, cut).map(|slot| (game, slot))) else {
        return unsafe { original(dc, sheet, x, y, width, height, cut) };
    };

    match texture(game, slot) {
        Some(texture) => unsafe { (game.surface)(dc, texture, x, y, width, height) },
        None => unsafe { original(dc, sheet, x, y, width, height, cut) },
    }

    if framed(slot) {
        let size = FRAME * 9 / 10;
        unsafe { original(dc, sheet, x - 1, y - 1, size, size, FRAME_CUT) };
    }
}
