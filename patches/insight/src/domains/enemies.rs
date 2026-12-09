use std::{array, mem, sync::OnceLock};

use crate::common::layout::{self, Forward, Game};

use super::art;

const WORD: usize = size_of::<usize>();
const CELL: usize = size_of::<i32>();
const KEYS: usize = 16;
const ADDED: [usize; 2] = [13, 14];
const TRAITLESS: usize = 9;

static DRAW: OnceLock<Forward> = OnceLock::new();
static HOLD: OnceLock<Forward> = OnceLock::new();

struct Order {
    cells: [usize; KEYS],
    saved: [i32; KEYS],
}

pub(super) fn install(game: &Game) -> bool {
    let at = &game.at.enemies;
    let hooks = [(&at.draw, draw as Forward, &DRAW), (&at.hold, hold as Forward, &HOLD)];

    hooks.into_iter().all(|(head, target, original)| layout::hook(game, head, target as usize).is_some_and(|trampoline| original.set(unsafe { mem::transmute::<usize, Forward>(trampoline) }).is_ok()))
}

fn word(at: usize) -> usize {
    unsafe { (at as *const usize).read() }
}

fn cells(game: &Game) -> Option<[usize; KEYS]> {
    let (begin, end) = (word(game.table), word(game.table + WORD));
    if begin == 0 || end < begin + KEYS * 3 * WORD {
        return None;
    }

    let rows: [(usize, usize); KEYS] = array::from_fn(|key| (word(begin + key * 3 * WORD), word(begin + key * 3 * WORD + WORD)));
    rows.iter().all(|&(cells, end)| cells != 0 && end >= cells + CELL).then(|| rows.map(|(cells, _)| cells))
}

fn reorder(game: &Game) -> Option<Order> {
    let cells = cells(game)?;
    let saved = cells.map(|cell| unsafe { (cell as *const i32).read() });

    let mut sorted: [usize; KEYS] = array::from_fn(|key| key);
    sorted.sort_by_key(|&key| (saved[key], key));

    let mut order = [0; KEYS];
    let mut next = 0;
    for key in sorted.into_iter().filter(|key| !ADDED.contains(key)) {
        if key == TRAITLESS {
            for added in ADDED {
                order[next] = added;
                next += 1;
            }
        }
        order[next] = key;
        next += 1;
    }

    if next != KEYS {
        return None;
    }

    for (rank, key) in (0..).zip(order) {
        unsafe { (cells[key] as *mut i32).write(rank) };
    }

    Some(Order { cells, saved })
}

impl Drop for Order {
    fn drop(&mut self) {
        for (cell, value) in self.cells.into_iter().zip(self.saved) {
            unsafe { (cell as *mut i32).write(value) };
        }
    }
}

unsafe extern "C" fn draw(panel: usize, b: usize, c: usize, d: usize, e: usize, f: usize) -> u64 {
    let Some(&original) = DRAW.get() else {
        return 0;
    };

    let order = layout::game().and_then(reorder);
    let result = art::during(art::ENEMY, art::Marks::PLAIN, || unsafe { original(panel, b, c, d, e, f) });
    drop(order);
    result
}

unsafe extern "C" fn hold(panel: usize, b: usize, c: usize, d: usize, e: usize, f: usize) -> u64 {
    let Some(&original) = HOLD.get() else {
        return 0;
    };

    let order = layout::game().and_then(reorder);
    let result = unsafe { original(panel, b, c, d, e, f) };
    drop(order);
    result
}
