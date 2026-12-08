use std::{
    ptr, slice,
    sync::atomic::{AtomicBool, Ordering},
};

use proxy::log;

use super::layout::Game;

const WORD: usize = size_of::<usize>();
const KEY: usize = size_of::<i32>();
const COMMON: usize = 10;
const TRAITLESS: i32 = 9;
pub(crate) const ADDED: [i32; 2] = [13, 14];

static UNSPLICED: AtomicBool = AtomicBool::new(false);

pub(crate) struct Splice {
    vector: usize,
    at: usize,
    count: usize,
}

pub(crate) fn splice(game: &Game, added: &[i32]) -> Option<Splice> {
    let splice = place(game.order, added);
    if splice.is_none() && !UNSPLICED.swap(true, Ordering::Relaxed) {
        log::warn("insight: the game's trait order is not the ten keys it should be; Witch and Eva Angel are left out of the rows and the filter");
    }
    splice
}

fn place(vector: usize, added: &[i32]) -> Option<Splice> {
    let read = |offset: usize| unsafe { ((vector + offset) as *const usize).read() };
    let (begin, end, capacity) = (read(0), read(WORD), read(2 * WORD));
    let count = added.len();

    if begin == 0 || end.wrapping_sub(begin) != COMMON * KEY || capacity.wrapping_sub(begin) < (COMMON + count) * KEY {
        return None;
    }

    let keys = unsafe { slice::from_raw_parts_mut(begin as *mut i32, COMMON + count) };
    let at = keys[..COMMON].iter().position(|&key| key == TRAITLESS)?;

    if keys[..COMMON].iter().any(|key| ADDED.contains(key)) {
        return None;
    }

    keys.copy_within(at..COMMON, at + count);
    keys[at..at + count].copy_from_slice(added);
    unsafe { ptr::write_volatile((vector + WORD) as *mut usize, begin + (COMMON + count) * KEY) };

    Some(Splice { vector, at, count })
}

impl Drop for Splice {
    fn drop(&mut self) {
        let begin = unsafe { (self.vector as *const usize).read() };
        let keys = unsafe { slice::from_raw_parts_mut(begin as *mut i32, COMMON + self.count) };

        keys.copy_within(self.at + self.count.., self.at);
        unsafe { ptr::write_volatile((self.vector + WORD) as *mut usize, begin + COMMON * KEY) };
    }
}
