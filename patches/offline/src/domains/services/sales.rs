use std::{ffi::c_void, mem, ptr, sync::OnceLock};

use proxy::{Build, image, log};

use crate::common::screen;

type OnClosed = unsafe extern "C" fn(*mut c_void, i32);

struct Target {
    build: &'static str,
    offset: usize,
    expected: &'static [u8],
    replacement: &'static [u8],
}

struct Close {
    build: &'static str,
    offset: usize,
    head: &'static [u8],
}

const PACK_PAGES: [i32; 4] = [0x10, 0x21, 0x64, 0x65];
const CLOSED_BY_PLAYER: i32 = 0;

const EMPTY_TABLE_X86: &[u8] = &[0x48, 0x8d, 0x47, 0x58, 0x48, 0x89, 0x47, 0x50, 0x31, 0xc0, 0x48, 0x89, 0x47, 0x58, 0x48, 0x89, 0x47, 0x60, 0xc3];
const EMPTY_TABLE_ARM64: &[u8] = &[0x08, 0x60, 0x01, 0x91, 0x08, 0x28, 0x00, 0xf9, 0x1f, 0x2c, 0x00, 0xf9, 0x1f, 0x30, 0x00, 0xf9, 0xc0, 0x03, 0x5f, 0xd6];
const EMPTY_TABLE_ARM: &[u8] = &[0x2c, 0x10, 0x80, 0xe2, 0x28, 0x10, 0x80, 0xe5, 0x00, 0x10, 0xa0, 0xe3, 0x2c, 0x10, 0x80, 0xe5, 0x30, 0x10, 0x80, 0xe5, 0x1e, 0xff, 0x2f, 0xe1];
const EMPTY_TABLE_I386: &[u8] = &[0x8b, 0x44, 0x24, 0x04, 0x8d, 0x48, 0x2c, 0x89, 0x48, 0x28, 0x31, 0xc9, 0x89, 0x48, 0x2c, 0x89, 0x48, 0x30, 0xc3];

const TABLE: &[Target] = &[
    Target {
        build: "11b681f0f4ade956a112e09769917aed4d6c2b0e",
        offset: 0x66_89f0,
        expected: &[0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x53, 0x48, 0x81, 0xec],
        replacement: EMPTY_TABLE_X86,
    },
    Target {
        build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a",
        offset: 0x62_59e4,
        expected: &[0xfd, 0x7b, 0xba, 0xa9, 0xfc, 0x6f, 0x01, 0xa9, 0xfa, 0x67, 0x02, 0xa9, 0xf8, 0x5f, 0x03, 0xa9],
        replacement: EMPTY_TABLE_ARM64,
    },
    Target {
        build: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e",
        offset: 0x51_d974,
        expected: &[0xf0, 0x4f, 0x2d, 0xe9, 0x1c, 0xb0, 0x8d, 0xe2, 0x04, 0xd0, 0x4d, 0xe2, 0x04, 0x8b, 0x2d, 0xed],
        replacement: EMPTY_TABLE_ARM,
    },
    Target {
        build: "5dceb1d1188b0bede090e70987aa823161a08844",
        offset: 0x62_ea50,
        expected: &[0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x81, 0xec, 0x0c, 0x01, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00],
        replacement: EMPTY_TABLE_I386,
    },
];

const CLOSERS: &[Close] = &[
    Close {
        build: "11b681f0f4ade956a112e09769917aed4d6c2b0e",
        offset: 0x82_0990,
        head: &[0x55, 0x48, 0x89, 0xe5, 0x53, 0x50, 0x89, 0xf3, 0xe8, 0x13, 0x81, 0xfb, 0xff, 0x83, 0xb8, 0x08, 0x31, 0x00, 0x00, 0x00],
    },
    Close {
        build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a",
        offset: 0x7a_8310,
        head: &[0xfd, 0x7b, 0xbe, 0xa9, 0xf3, 0x0b, 0x00, 0xf9, 0xfd, 0x03, 0x00, 0x91, 0xf3, 0x03, 0x01, 0x2a, 0xa8, 0xf4, 0xfe, 0x97, 0x08, 0x08, 0x71, 0xb9],
    },
    Close {
        build: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e",
        offset: 0x6c_8494,
        head: &[0x70, 0x4c, 0x2d, 0xe9, 0x10, 0xb0, 0x8d, 0xe2, 0x01, 0x40, 0xa0, 0xe1, 0xb2, 0xd8, 0xfe, 0xeb, 0x58, 0x50, 0x02, 0xe3, 0x05, 0x00, 0x90, 0xe7],
    },
    Close {
        build: "5dceb1d1188b0bede090e70987aa823161a08844",
        offset: 0x80_7660,
        head: &[0x55, 0x89, 0xe5, 0x53, 0x56, 0x83, 0xec, 0x10, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x5b, 0x81, 0xc3, 0xbb, 0xef, 0x44, 0x00, 0x8b, 0x75, 0x0c, 0xe8, 0xe4, 0x1c, 0xfb, 0xff, 0x83, 0xb8, 0x00, 0x20, 0x00, 0x00, 0x00],
    },
];

static CLOSER: OnceLock<OnClosed> = OnceLock::new();

pub(crate) fn install(build: &Build) {
    empty(build);
    closer(build);
}

fn empty(build: &Build) {
    let Some(target) = TABLE.iter().find(|target| target.build == build.id) else {
        log::warn("offline: no item pack loader address for this build; the sales stay as they are");
        return;
    };

    let Some(base) = image::base() else {
        log::warn("offline: the game library's base could not be found; the sales stay as they are");
        return;
    };

    if !image::holds(base, target.offset, target.expected) {
        log::warn("offline: the item pack loader does not match; the sales stay as they are");
        return;
    }

    if !image::patch(base, target.offset, target.replacement) {
        log::warn("offline: the item pack loader could not be patched; the sales stay as they are");
    }
}

fn closer(build: &Build) {
    let Some(at) = CLOSERS.iter().find(|at| at.build == build.id) else {
        log::warn("offline: no page close address for this build; a sale page the game opens by itself can lock the screen");
        return;
    };

    let Some(base) = image::base() else {
        log::warn("offline: the game library's base could not be found; a sale page the game opens by itself can lock the screen");
        return;
    };

    if !image::holds(base, at.offset, at.head) {
        log::warn("offline: the page close routine does not match; a sale page the game opens by itself can lock the screen");
        return;
    }

    if CLOSER.set(unsafe { mem::transmute::<usize, OnClosed>(base + at.offset) }).is_err() {
        log::warn("offline: the page close routine was set twice");
    }
}

pub(crate) fn decline() {
    let Some(close) = CLOSER.get() else {
        return;
    };

    let Some(page) = screen::take_request(&PACK_PAGES) else {
        return;
    };

    unsafe { close(ptr::null_mut(), CLOSED_BY_PLAYER) };
    log::info(&format!("offline: sale page {page} is closed before it opens, as if the player closed it"));
}
