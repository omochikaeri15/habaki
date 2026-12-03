use std::sync::{Mutex, OnceLock};

use proxy::{Build, log};

use super::{catalog, image, webview};

const PAGE: usize = 0x3108;
const BUSY: usize = 0x310c;
const REQUESTED: usize = 0x3110;
const STATE: usize = 0x396e74;
const FADE: usize = 0x396e7c;
const PENDING: i32 = 2;
const NO_PAGE: i32 = -1;
const LAST_STEP: i32 = 8;
const FADED: i32 = 10;
const DIM: usize = 0x396e78;
const OPTIONS: usize = 0x22d0;
const GACHA_KIND: usize = 0x33604c;
const RARE: i32 = 0;
const BANNER_ON: usize = 0x6c;

struct Addresses {
    build: &'static str,
    app: usize,
}

const TABLE: &[Addresses] = &[
    Addresses { build: "11b681f0f4ade956a112e09769917aed4d6c2b0e", app: 0xc4_1340 },
    Addresses { build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a", app: 0xb7_2950 },
];

static APP: OnceLock<usize> = OnceLock::new();
static SWITCHED: Mutex<bool> = Mutex::new(false);

pub(crate) fn install(build: &Build) {
    let Some(at) = TABLE.iter().find(|at| at.build == build.id) else {
        log::warn("offline: no application address for this build; web pages fade in and out as they do online");
        return;
    };

    let Some(base) = image::base() else {
        log::warn("offline: the game library's base could not be found; web pages fade in and out as they do online");
        return;
    };

    if APP.set(base + at.app).is_err() {
        log::warn("offline: the application address was set twice");
    }
}

fn read(app: usize, offset: usize) -> i32 {
    unsafe { ((app + offset) as *const i32).read() }
}

fn write(app: usize, offset: usize, value: i32) {
    unsafe { ((app + offset) as *mut i32).write(value) }
}

fn requested(app: usize) -> bool {
    unsafe { ((app + REQUESTED) as *const u8).read() != 0 }
}

fn pending(app: usize) -> bool {
    read(app, STATE) == PENDING || read(app, DIM) == PENDING
}

pub(crate) fn app() -> Option<usize> {
    APP.get().copied()
}

pub(crate) fn hasten() {
    let Some(&app) = APP.get() else {
        return;
    };

    if !pending(app) {
        return;
    }

    if requested(app) {
        write(app, FADE, FADED);
    } else if read(app, FADE) < LAST_STEP {
        write(app, FADE, LAST_STEP);
    }
}

pub(crate) fn art() {
    let Some(&app) = APP.get() else {
        return;
    };

    let Ok(mut done) = SWITCHED.lock() else {
        return;
    };
    if *done {
        return;
    }

    if read(app, GACHA_KIND) != RARE {
        return;
    }
    let mut node = unsafe { ((app + OPTIONS) as *const usize).read() };
    while node != 0 {
        let key = unsafe { ((node + 0x20) as *const i32).read() };
        if key == RARE {
            break;
        }
        node = unsafe { ((node + if key > RARE { 0 } else { 8 }) as *const usize).read() };
    }
    if node == 0 {
        return;
    }

    let (begin, end) = unsafe { (((node + 0x28) as *const usize).read(), ((node + 0x30) as *const usize).read()) };
    if begin == 0 || end <= begin {
        return;
    }
    *done = true;

    let count = (end - begin) / 8;
    let mut switched = 0;
    for set in catalog::catalog().banners.iter().flat_map(|banner| [Some(banner.set), banner.alternate]).flatten() {
        let set = set as usize;
        if set >= count {
            continue;
        }
        let row = unsafe { ((begin + set * 8) as *const usize).read() };
        if row == 0 {
            continue;
        }
        let flag = (row + BANNER_ON) as *mut u8;
        if unsafe { flag.read() } == 0 {
            unsafe { flag.write(1) };
            switched += 1;
        }
    }
    log::info(&format!("offline: banner art switched on for {switched} of the scheduled sets ({count} option rows)"));
}

pub(crate) fn settle() {
    let Some(&app) = APP.get() else {
        return;
    };

    if !pending(app) || !webview::idle() {
        return;
    }

    if requested(app) || read(app, FADE) <= LAST_STEP {
        write(app, FADE, 0);
        return;
    }

    if read(app, PAGE) == NO_PAGE && read(app, BUSY) == 0 && read(app, FADE) > LAST_STEP {
        if read(app, STATE) == PENDING {
            write(app, STATE, 0);
        }
        if read(app, DIM) == PENDING {
            write(app, DIM, 1);
        }
        write(app, FADE, 0);
        log::info("offline: a screen was left waiting for a page that never came; it is released");
    }
}
