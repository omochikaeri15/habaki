use std::sync::{Mutex, OnceLock};

use proxy::{Build, log};

use super::{image, webview};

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
const SCENE: usize = 0x3200;
const SCREEN: usize = 0x32fd2c;
const LOCKS: [usize; 3] = [0x32dde0, 0x32e7a5, 0x32e7a6];

struct Addresses {
    build: &'static str,
    app: usize,
}

const TABLE: &[Addresses] = &[
    Addresses { build: "11b681f0f4ade956a112e09769917aed4d6c2b0e", app: 0xc4_1340 },
    Addresses { build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a", app: 0xb7_2950 },
];

static APP: OnceLock<usize> = OnceLock::new();
static LAST: Mutex<[i32; 11]> = Mutex::new([i32::MIN; 11]);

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

pub(crate) fn trace() {
    let Some(&app) = APP.get() else {
        return;
    };

    let lock = |offset: usize| i32::from(unsafe { ((app + offset) as *const u8).read() });
    let now = [read(app, SCENE), read(app, SCREEN), read(app, STATE), read(app, DIM), read(app, FADE), read(app, PAGE), read(app, BUSY), i32::from(requested(app)), lock(LOCKS[0]), lock(LOCKS[1]), lock(LOCKS[2])];
    let Ok(mut last) = LAST.lock() else {
        return;
    };
    if *last != now {
        *last = now;
        log::info(&format!("offline: screen trace scene {} screen {} state {} dim {} fade {} page {} busy {} asked {} locks {} {} {}", now[0], now[1], now[2], now[3], now[4], now[5], now[6], now[7], now[8], now[9], now[10]));
    }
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
