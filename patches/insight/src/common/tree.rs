use std::cmp::Ordering;

use super::layout::Game;

const WORD: usize = size_of::<usize>();
const RIGHT: usize = WORD;
const PARENT: usize = 2 * WORD;
const COLOR: usize = 3 * WORD;
const KEY: usize = COLOR + 4;
const VALUE: usize = KEY + 4;
const NODE: usize = (VALUE + 1).next_multiple_of(WORD);
const ROOT: usize = WORD;
const SIZE: usize = 2 * WORD;

fn word(at: usize) -> usize {
    unsafe { (at as *const usize).read() }
}

fn put(at: usize, value: usize) {
    unsafe { (at as *mut usize).write(value) };
}

pub(crate) fn get(map: usize, key: i32) -> Option<bool> {
    let mut node = word(map + ROOT);

    while node != 0 {
        node = match key.cmp(&unsafe { ((node + KEY) as *const i32).read() }) {
            Ordering::Less => word(node),
            Ordering::Greater => word(node + RIGHT),
            Ordering::Equal => return Some(unsafe { ((node + VALUE) as *const u8).read() } != 0),
        };
    }

    None
}

pub(crate) fn size(map: usize) -> usize {
    word(map + SIZE)
}

pub(crate) fn set(game: &Game, map: usize, key: i32, value: bool) -> bool {
    let end = map + ROOT;
    let (mut parent, mut link, mut node) = (end, end, word(end));

    while node != 0 {
        match key.cmp(&unsafe { ((node + KEY) as *const i32).read() }) {
            Ordering::Less => (parent, link, node) = (node, node, word(node)),
            Ordering::Greater => (parent, link, node) = (node, node + RIGHT, word(node + RIGHT)),
            Ordering::Equal => {
                unsafe { ((node + VALUE) as *mut u8).write(u8::from(value)) };
                return true;
            }
        }
    }

    let fresh = unsafe { (game.new)(NODE) } as usize;
    if fresh == 0 {
        return false;
    }

    put(fresh, 0);
    put(fresh + RIGHT, 0);
    put(fresh + PARENT, parent);
    unsafe { ((fresh + COLOR) as *mut u8).write(0) };
    unsafe { ((fresh + KEY) as *mut i32).write(key) };
    unsafe { ((fresh + VALUE) as *mut u8).write(u8::from(value)) };
    put(link, fresh);

    let leftmost = word(word(map));
    if leftmost != 0 {
        put(map, leftmost);
    }

    unsafe { (game.balance)(word(end), fresh) };
    put(map + SIZE, size(map) + 1);
    true
}
