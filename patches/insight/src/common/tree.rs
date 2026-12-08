use std::{cmp::Ordering, ffi::CStr};

use super::{layout::Game, strings};

const WORD: usize = size_of::<usize>();
const RIGHT: usize = WORD;
const PARENT: usize = 2 * WORD;
const COLOR: usize = 3 * WORD;
const KEY: usize = COLOR + 4;
const VALUE: usize = KEY + 4;
const NODE: usize = (VALUE + 1).next_multiple_of(WORD);
const ROOT: usize = WORD;
const SIZE: usize = 2 * WORD;
const POINTEE: usize = 5 * WORD;
const TEXT_KEY: usize = 4 * WORD;
const TEXT_VALUE: usize = 7 * WORD;
const TEXT_NODE: usize = 10 * WORD;
const DEPTH: usize = 64;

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

pub(crate) fn values(map: usize, mut visit: impl FnMut(usize)) {
    let mut stack = [0; DEPTH];
    let mut depth = 0;

    let root = word(map + ROOT);
    if root != 0 {
        stack[0] = root;
        depth = 1;
    }

    while depth > 0 {
        depth -= 1;
        let node = stack[depth];
        visit(word(node + POINTEE));

        for child in [word(node), word(node + RIGHT)] {
            if child != 0 && depth < DEPTH {
                stack[depth] = child;
                depth += 1;
            }
        }
    }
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

    unsafe { ((fresh + KEY) as *mut i32).write(key) };
    unsafe { ((fresh + VALUE) as *mut u8).write(u8::from(value)) };
    attach(game, map, parent, link, fresh);
    true
}

pub(crate) fn insert_text(game: &Game, map: usize, key: &CStr, value: &CStr) -> bool {
    let wanted = key.to_bytes();
    let end = map + ROOT;
    let (mut parent, mut link, mut node) = (end, end, word(end));

    while node != 0 {
        match wanted.cmp(strings::bytes(node + TEXT_KEY)) {
            Ordering::Less => (parent, link, node) = (node, node, word(node)),
            Ordering::Greater => (parent, link, node) = (node, node + RIGHT, word(node + RIGHT)),
            Ordering::Equal => return true,
        }
    }

    let fresh = unsafe { (game.new)(TEXT_NODE) } as usize;
    if fresh == 0 {
        return false;
    }

    for offset in (TEXT_KEY..TEXT_NODE).step_by(WORD) {
        put(fresh + offset, 0);
    }

    unsafe { (game.assign)((fresh + TEXT_KEY) as *mut _, key.as_ptr()) };
    unsafe { (game.assign)((fresh + TEXT_VALUE) as *mut _, value.as_ptr()) };
    attach(game, map, parent, link, fresh);
    true
}

fn attach(game: &Game, map: usize, parent: usize, link: usize, fresh: usize) {
    let end = map + ROOT;

    put(fresh, 0);
    put(fresh + RIGHT, 0);
    put(fresh + PARENT, parent);
    unsafe { ((fresh + COLOR) as *mut u8).write(0) };
    put(link, fresh);

    let leftmost = word(word(map));
    if leftmost != 0 {
        put(map, leftmost);
    }

    unsafe { (game.balance)(word(end), fresh) };
    put(map + SIZE, size(map) + 1);
}
