use std::{
    ffi::c_void,
    mem,
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

use proxy::log;

use crate::common::{
    layout::{self, Game},
    order::{self, Splice},
    tree,
};

use super::{art, names};

const CAT: i32 = 0;
const TALENTS: i32 = 1;

type Panel = unsafe extern "C" fn(i32, i32, *const *const c_void, *const c_void, *const c_void, *const c_void, *const c_void, i32, i32);
type Forward = unsafe extern "C" fn(usize, usize, usize, usize, usize, usize) -> u64;

static PANEL: OnceLock<Panel> = OnceLock::new();
static HOLD: OnceLock<Forward> = OnceLock::new();
static UNSPLICED: AtomicBool = AtomicBool::new(false);

pub(super) fn install(game: &Game) -> bool {
    let panel = layout::hook(game, &game.at.panel, draw as Panel as usize).is_some_and(|trampoline| PANEL.set(unsafe { mem::transmute::<usize, Panel>(trampoline) }).is_ok());
    let hold = layout::hook(game, &game.at.hold, hold as Forward as usize).is_some_and(|trampoline| HOLD.set(unsafe { mem::transmute::<usize, Forward>(trampoline) }).is_ok());

    panel && hold
}

pub(super) fn spliced(game: &Game) -> Option<Splice> {
    let splice = order::splice(game.order);
    if splice.is_none() && !UNSPLICED.swap(true, Ordering::Relaxed) {
        log::warn("insight: the game's trait order is not the ten keys it should be; Witch and Eva Angel are left out of the rows");
    }
    splice
}

pub(super) fn targets(game: &Game, unit: i32, form: i32) -> [bool; 2] {
    [game.witch, game.eva].map(|targets| unsafe { targets(CAT, unit, form, TALENTS) } != 0)
}

unsafe extern "C" fn draw(unit: i32, form: i32, sheet: *const *const c_void, attribute: *const c_void, effect: *const c_void, grade: *const c_void, shadow: *const c_void, x: i32, y: i32) {
    let Some(&original) = PANEL.get() else {
        return;
    };

    let Some(game) = layout::game() else {
        return unsafe { original(unit, form, sheet, attribute, effect, grade, shadow, x, y) };
    };

    let lit = targets(game, unit, form);
    tree::set(game, game.traits, 13, lit[0]);
    tree::set(game, game.traits, 14, lit[1]);

    let marks = art::marks(game, unit, form, lit);
    let splice = spliced(game);
    art::during(art::PANEL, marks, || unsafe { original(unit, form, sheet, attribute, effect, grade, shadow, x, y) });
    drop(splice);
}

unsafe extern "C" fn hold(a: usize, b: usize, c: usize, d: usize, e: usize, f: usize) -> u64 {
    let Some(&original) = HOLD.get() else {
        return 0;
    };

    let Some(game) = layout::game() else {
        return unsafe { original(a, b, c, d, e, f) };
    };

    names::fill(game);
    let splice = spliced(game);
    let result = unsafe { original(a, b, c, d, e, f) };
    drop(splice);
    result
}
