use std::sync::{
    OnceLock,
    atomic::{AtomicU8, Ordering},
};

use proxy::{Build, image, log};

use crate::common::screen;

const SHOWN: u8 = 0;
const HIDDEN: u8 = 1;
const STUCK: u8 = 2;

struct Branch {
    build: &'static str,
    offset: usize,
    head: &'static [u8],
    original: &'static [u8],
    skip: &'static [u8],
}

const TABLE: &[Branch] = &[
    Branch {
        build: "11b681f0f4ade956a112e09769917aed4d6c2b0e",
        offset: 0x8b_c9e2,
        head: &[0xe8, 0xd9, 0x04, 0xd9, 0xff, 0x83, 0xf8, 0xff],
        original: &[0x0f, 0x84, 0xfd, 0x09, 0x00, 0x00],
        skip: &[0xe9, 0xfe, 0x09, 0x00, 0x00, 0x90],
    },
    Branch {
        build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a",
        offset: 0x83_2e88,
        head: &[0xe8, 0x64, 0xf7, 0x97, 0x1f, 0x04, 0x00, 0x31],
        original: &[0x80, 0x35, 0x00, 0x54],
        skip: &[0xac, 0x01, 0x00, 0x14],
    },
    Branch {
        build: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e",
        offset: 0x76_5834,
        head: &[0x65, 0x72, 0xf6, 0xeb, 0x01, 0x00, 0x70, 0xe3],
        original: &[0x85, 0x01, 0x00, 0x0a],
        skip: &[0x85, 0x01, 0x00, 0xea],
    },
    Branch {
        build: "5dceb1d1188b0bede090e70987aa823161a08844",
        offset: 0x8b_2beb,
        head: &[0xe8, 0x80, 0xe2, 0xd5, 0xff, 0x83, 0xf8, 0xff],
        original: &[0x0f, 0x84, 0x9b, 0x05, 0x00, 0x00],
        skip: &[0xe9, 0x9c, 0x05, 0x00, 0x00, 0x90],
    },
];

static BRANCH: OnceLock<(usize, &'static Branch)> = OnceLock::new();
static STATE: AtomicU8 = AtomicU8::new(SHOWN);

pub(crate) fn install(build: &Build) {
    let Some(branch) = TABLE.iter().find(|branch| branch.build == build.id) else {
        log::warn("offline: no gacha ticket count address for this build; it stays shown while the gacha is off");
        return;
    };

    let Some(base) = image::base() else {
        log::warn("offline: the game library's base could not be found; the gacha ticket count stays shown while the gacha is off");
        return;
    };

    if !image::holds(base, branch.offset, branch.head) || !image::holds(base, branch.offset + branch.head.len(), branch.original) {
        log::warn("offline: the gacha ticket count's code does not match; it stays shown while the gacha is off");
        return;
    }

    if BRANCH.set((base, branch)).is_err() {
        log::warn("offline: the gacha ticket count was located twice");
    }
}

pub(crate) fn settle() {
    let (Some(&(base, branch)), Some(off)) = (BRANCH.get(), screen::gacha_off()) else {
        return;
    };

    let state = STATE.load(Ordering::Acquire);
    let wanted = if off { HIDDEN } else { SHOWN };
    if state == STUCK || state == wanted {
        return;
    }

    let at = branch.offset + branch.head.len();
    let (from, to) = if off { (branch.original, branch.skip) } else { (branch.skip, branch.original) };
    if image::holds(base, at, from) && image::patch(base, at, to) {
        STATE.store(wanted, Ordering::Release);
        log::info(if off { "offline: the gacha is off; its ticket count is hidden" } else { "offline: the gacha is on; its ticket count is shown" });
    } else {
        STATE.store(STUCK, Ordering::Release);
        log::error("offline: the gacha ticket count could not be switched; it stays as it is");
    }
}
