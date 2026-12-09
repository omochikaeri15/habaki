use std::ops::RangeInclusive;

use proxy::{Build, image, log};

const CHALLENGE: RangeInclusive<i32> = 12_000..=12_999;

struct Comparator {
    build: &'static str,
    offset: usize,
    head: &'static [u8],
}

const TABLE: &[Comparator] = &[
    Comparator { build: "11b681f0f4ade956a112e09769917aed4d6c2b0e", offset: 0x7e_9f20, head: &[0x8b, 0x07, 0x3b, 0x06, 0x0f, 0x9c, 0xc0, 0xc3, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc] },
    Comparator { build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a", offset: 0x77_4d18, head: &[0x08, 0x00, 0x40, 0xb9, 0x29, 0x00, 0x40, 0xb9, 0x1f, 0x01, 0x09, 0x6b, 0xe0, 0xa7, 0x9f, 0x1a] },
    Comparator { build: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e", offset: 0x68_f504, head: &[0x00, 0x20, 0x90, 0xe5, 0x00, 0x00, 0xa0, 0xe3, 0x00, 0x10, 0x91, 0xe5] },
    Comparator { build: "5dceb1d1188b0bede090e70987aa823161a08844", offset: 0x7c_b220, head: &[0x8b, 0x44, 0x24, 0x08, 0x8b, 0x4c, 0x24, 0x04] },
];

type Less = extern "C" fn(*const [i32; 2], *const [i32; 2]) -> bool;

pub(crate) fn install(build: &Build) {
    let Some(at) = TABLE.iter().find(|at| at.build == build.id) else {
        log::warn("offline: no map list order address for this build; an old event map can show below Challenge Battle");
        return;
    };

    let Some(base) = image::base() else {
        log::warn("offline: the game library's base could not be found; an old event map can show below Challenge Battle");
        return;
    };

    if !image::detour(base, at.offset, at.head, less as Less as usize) {
        log::warn("offline: the map list's order code does not match; an old event map can show below Challenge Battle");
    }
}

fn rank(entry: *const [i32; 2]) -> i32 {
    let [order, map] = unsafe { entry.read() };
    if CHALLENGE.contains(&map) { i32::MIN } else { order }
}

extern "C" fn less(a: *const [i32; 2], b: *const [i32; 2]) -> bool {
    rank(a) < rank(b)
}
