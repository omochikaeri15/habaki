use std::{mem, sync::OnceLock};

use crate::common::{
    layout::{self, Game},
    tree,
};

use super::{art, names, panel};

const WORD: usize = size_of::<usize>();

type Forward = unsafe extern "C" fn(usize, usize, usize, usize, usize, usize) -> u64;

static DRAW: OnceLock<Forward> = OnceLock::new();
static UPDATE: OnceLock<Forward> = OnceLock::new();
static SET_UNIT: OnceLock<Forward> = OnceLock::new();

pub(super) fn install(game: &Game) -> bool {
    let hooks = [(&game.at.guide_draw, draw as Forward, &DRAW), (&game.at.guide_update, update as Forward, &UPDATE), (&game.at.set_unit, set_unit as Forward, &SET_UNIT)];

    hooks.into_iter().all(|(head, target, original)| layout::hook(game, head, target as usize).is_some_and(|trampoline| original.set(unsafe { mem::transmute::<usize, Forward>(trampoline) }).is_ok()))
}

fn shown(game: &Game, profile: usize) -> Option<(i32, i32)> {
    let at = &game.at.profile;
    let read = |offset: usize| unsafe { ((profile + offset) as *const i32).read() };
    let (begin, end) = unsafe { (((profile + at.units) as *const usize).read(), ((profile + at.units + WORD) as *const usize).read()) };
    let index = usize::try_from(read(at.index)).ok().filter(|&index| begin != 0 && begin + (index + 1) * size_of::<i32>() <= end)?;

    Some((unsafe { ((begin + index * size_of::<i32>()) as *const i32).read() }, read(at.form)))
}

unsafe extern "C" fn draw(profile: usize, b: usize, c: usize, d: usize, e: usize, f: usize) -> u64 {
    let Some(&original) = DRAW.get() else {
        return 0;
    };

    let Some((game, (unit, form))) = layout::game().and_then(|game| shown(game, profile).map(|shown| (game, shown))) else {
        return unsafe { original(profile, b, c, d, e, f) };
    };

    let map = profile + game.at.profile.map;
    let lit = [13, 14].map(|key| tree::get(map, key) == Some(true));
    let marks = art::marks(game, unit, form, lit);
    let splice = panel::spliced(game);
    let result = art::during(art::GUIDE, marks, || unsafe { original(profile, b, c, d, e, f) });
    drop(splice);
    result
}

unsafe extern "C" fn update(profile: usize, b: usize, c: usize, d: usize, e: usize, f: usize) -> u64 {
    let Some(&original) = UPDATE.get() else {
        return 0;
    };

    let Some(game) = layout::game() else {
        return unsafe { original(profile, b, c, d, e, f) };
    };

    names::fill(game);
    let splice = panel::spliced(game);
    let result = unsafe { original(profile, b, c, d, e, f) };
    drop(splice);
    result
}

unsafe extern "C" fn set_unit(profile: usize, b: usize, c: usize, d: usize, e: usize, f: usize) -> u64 {
    let Some(&original) = SET_UNIT.get() else {
        return 0;
    };

    let result = unsafe { original(profile, b, c, d, e, f) };

    let Some(game) = layout::game() else {
        return result;
    };

    let map = profile + game.at.profile.map;
    if tree::size(map) != 0
        && let Some((unit, form)) = shown(game, profile)
    {
        let lit = panel::targets(game, unit, form);
        tree::set(game, map, 13, lit[0]);
        tree::set(game, map, 14, lit[1]);
    }

    result
}
