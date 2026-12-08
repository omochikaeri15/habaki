use std::sync::atomic::{AtomicUsize, Ordering};

use crate::{
    common::{
        layout::{self, Game},
        order::ADDED,
        tree,
    },
    domains::panel,
};

use super::shim;

const NOTHING: i32 = 16;

static ORIGINAL: AtomicUsize = AtomicUsize::new(0);

pub(super) fn install(game: &Game) -> bool {
    layout::hook(game, &game.at.filter.icons, shim::entry as extern "C" fn() as usize).map(|trampoline| ORIGINAL.store(trampoline, Ordering::Release)).is_some()
}

pub(super) extern "C" fn original() -> usize {
    ORIGINAL.load(Ordering::Acquire)
}

pub(super) extern "C" fn after(map: usize, unit: i32, form: i32, faction: i32, back: usize) {
    if faction != panel::CAT || map == 0 {
        return;
    }

    let Some(game) = layout::game() else {
        return;
    };

    if !game.at.filter.sites.contains(&back.wrapping_sub(game.base)) {
        return;
    }

    let lit = panel::targets(game, unit, form);
    for (key, lit) in ADDED.into_iter().zip(lit) {
        if lit {
            tree::set(game, map, key, true);
        }
    }

    if lit.contains(&true) && tree::get(map, NOTHING) == Some(true) {
        tree::set(game, map, NOTHING, false);
    }
}
