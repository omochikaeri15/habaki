use std::sync::{Mutex, OnceLock};

use proxy::{Build, image, log};

use crate::domains::{schedule::catalog, views::webview};

const PENDING: i32 = 2;
const NO_PAGE: i32 = -1;
const LAST_STEP: i32 = 8;
const FADED: i32 = 10;
const RARE: i32 = 0;
const GACHA_OFF: i32 = 4;
const MENU: i32 = 100;
const TITLE: i32 = 0;
const WORD: usize = size_of::<usize>();
const NODE_KEY: usize = 4 * WORD;
const NODE_BEGIN: usize = NODE_KEY + WORD;
const NODE_END: usize = NODE_KEY + 2 * WORD;

pub(crate) struct Layout {
    page: usize,
    busy: usize,
    requested: usize,
    state: usize,
    dim: usize,
    fade: usize,
    options: usize,
    gacha_state: usize,
    loaded: usize,
    pub(crate) special: usize,
    pub(super) ads: usize,
    pub(crate) club: usize,
    pub(crate) dialogs: usize,
    pub(crate) items: usize,
    banner_on: usize,
    scene: usize,
    pub(crate) menu: usize,
    pub(crate) phase: usize,
    covers: [usize; 3],
}

struct Addresses {
    build: &'static str,
    app: usize,
    layout: Layout,
}

const LP64: Layout = Layout { page: 0x3108, busy: 0x310c, requested: 0x3110, state: 0x39_6e74, dim: 0x39_6e78, fade: 0x39_6e7c, options: 0x22d0, gacha_state: 0x33_6044, loaded: 0x3c_3ee1, special: 0x39_7594, ads: 0x21b8, club: 0x1f90, dialogs: 0x2e10, items: 0x39_22a0, banner_on: 0x6c, scene: 0x3200, menu: 0x32_fd2c, phase: 0x32_fd34, covers: [0x33_1ccc, 0x33_2cf0, 0x40_a0ec] };
const ARMV7: Layout = Layout { page: 0x2058, busy: 0x205c, requested: 0x2060, state: 0x32_92fc, dim: 0x32_9300, fade: 0x32_9304, options: 0x16cc, gacha_state: 0x2c_8b0c, loaded: 0x35_4c4d, special: 0x32_994c, ads: 0x1640, club: 0x14a0, dialogs: 0x1ea0, items: 0x32_4728, banner_on: 0x48, scene: 0x2140, menu: 0x2c_2fdc, phase: 0x2c_2fe4, covers: [0x2c_4f7c, 0x2c_5fa0, 0x37_b9ac] };
const X86: Layout = Layout { page: 0x2000, busy: 0x2004, requested: 0x2008, state: 0x32_9288, dim: 0x32_928c, fade: 0x32_9290, options: 0x167c, gacha_state: 0x2c_8a9c, loaded: 0x35_4bcd, special: 0x32_98d8, ads: 0x15f0, club: 0x1454, dialogs: 0x1e50, items: 0x32_46b4, banner_on: 0x48, scene: 0x20e8, menu: 0x2c_2f70, phase: 0x2c_2f78, covers: [0x2c_4f10, 0x2c_5f34, 0x37_b92c] };

const TABLE: &[Addresses] = &[
    Addresses { build: "11b681f0f4ade956a112e09769917aed4d6c2b0e", app: 0xc4_1340, layout: LP64 },
    Addresses { build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a", app: 0xb7_2950, layout: LP64 },
    Addresses { build: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e", app: 0xa6_dde0, layout: ARMV7 },
    Addresses { build: "5dceb1d1188b0bede090e70987aa823161a08844", app: 0xc5_ca80, layout: X86 },
];

static APP: OnceLock<(usize, &'static Layout)> = OnceLock::new();
static SWITCHED: Mutex<bool> = Mutex::new(false);

pub(crate) fn install(build: &Build) {
    let Some(at) = TABLE.iter().find(|at| at.build == build.id) else {
        log::warn("offline: no application address for this build; web pages fade in and out as they do online and a sale page the game opens by itself can lock the screen");
        return;
    };

    let Some(base) = image::base() else {
        log::warn("offline: the game library's base could not be found; web pages fade in and out as they do online and a sale page the game opens by itself can lock the screen");
        return;
    };

    if APP.set((base + at.app, &at.layout)).is_err() {
        log::warn("offline: the application address was set twice");
    }
}

fn read(app: usize, offset: usize) -> i32 {
    unsafe { ((app + offset) as *const i32).read() }
}

fn write(app: usize, offset: usize, value: i32) {
    unsafe { ((app + offset) as *mut i32).write(value) }
}

fn requested(app: usize, at: &Layout) -> bool {
    unsafe { ((app + at.requested) as *const u8).read() != 0 }
}

fn pending(app: usize, at: &Layout) -> bool {
    read(app, at.state) == PENDING || read(app, at.dim) == PENDING
}

pub(crate) fn app() -> Option<usize> {
    APP.get().map(|&(app, _)| app)
}

pub(crate) fn layout() -> Option<&'static Layout> {
    APP.get().map(|&(_, layout)| layout)
}

pub(crate) fn take_request(pages: &[i32]) -> Option<i32> {
    let &(app, at) = APP.get()?;
    let page = read(app, at.page);
    if !requested(app, at) || read(app, at.busy) != 0 || !pages.contains(&page) {
        return None;
    }

    unsafe { ((app + at.requested) as *mut u8).write(0) };
    Some(page)
}

pub(crate) fn gacha_off() -> Option<bool> {
    APP.get().map(|&(app, at)| read(app, at.gacha_state) == GACHA_OFF)
}

pub(super) fn idle() -> bool {
    settled(&[TITLE]).is_some()
}

pub(crate) fn settled(pages: &[i32]) -> Option<i32> {
    let &(app, at) = APP.get()?;
    let page = read(app, at.menu);

    let quiet = read(app, at.scene) == MENU
        && pages.contains(&page)
        && read(app, at.phase) > 0
        && at.covers.iter().all(|cover| unsafe { ((app + cover) as *const u8).read() } == 0)
        && !dialogs(app, at)
        && read(app, at.busy) == 0
        && !requested(app, at)
        && !pending(app, at)
        && webview::idle();
    quiet.then_some(page)
}

pub(crate) fn dialog_open() -> bool {
    APP.get().is_some_and(|&(app, at)| dialogs(app, at))
}

pub(crate) fn covered() -> bool {
    APP.get().is_some_and(|&(app, at)| dialogs(app, at) || at.covers.iter().any(|cover| unsafe { ((app + cover) as *const u8).read() } != 0))
}

pub(crate) fn on_page(page: i32) -> bool {
    APP.get().is_some_and(|&(app, at)| read(app, at.scene) == MENU && read(app, at.menu) == page)
}

fn dialogs(app: usize, at: &Layout) -> bool {
    let dialog = |index: usize| unsafe { ((app + at.dialogs + index * WORD) as *const usize).read() };
    dialog(0) != dialog(1) || dialog(3) != dialog(4)
}

pub(crate) fn hasten() {
    let Some(&(app, at)) = APP.get() else {
        return;
    };

    if !pending(app, at) {
        return;
    }

    if requested(app, at) {
        write(app, at.fade, FADED);
    } else if read(app, at.fade) < LAST_STEP {
        write(app, at.fade, LAST_STEP);
    }
}

pub(super) fn art() {
    let Some(&(app, at)) = APP.get() else {
        return;
    };

    let Ok(mut done) = SWITCHED.lock() else {
        return;
    };
    if *done {
        return;
    }

    if unsafe { ((app + at.loaded) as *const u8).read() } == 0 {
        return;
    }
    let mut node = unsafe { ((app + at.options) as *const usize).read() };
    while node != 0 {
        let key = unsafe { ((node + NODE_KEY) as *const i32).read() };
        if key == RARE {
            break;
        }
        node = unsafe { ((node + if key > RARE { 0 } else { WORD }) as *const usize).read() };
    }
    if node == 0 {
        return;
    }

    let (begin, end) = unsafe { (((node + NODE_BEGIN) as *const usize).read(), ((node + NODE_END) as *const usize).read()) };
    if begin == 0 || end <= begin {
        return;
    }
    *done = true;

    let count = (end - begin) / WORD;
    let mut switched = 0;
    for set in catalog::tables().banners.iter().flat_map(|banner| [Some(banner.set), banner.alternate]).flatten() {
        let set = set as usize;
        if set >= count {
            continue;
        }
        let row = unsafe { ((begin + set * WORD) as *const usize).read() };
        if row == 0 {
            continue;
        }
        let flag = (row + at.banner_on) as *mut u8;
        if unsafe { flag.read() } == 0 {
            unsafe { flag.write(1) };
            switched += 1;
        }
    }
    log::info(&format!("offline: banner art switched on for {switched} of the scheduled sets ({count} option rows)"));
}

pub(super) fn settle() {
    let Some(&(app, at)) = APP.get() else {
        return;
    };

    if !pending(app, at) || !webview::idle() {
        return;
    }

    if requested(app, at) || read(app, at.fade) <= LAST_STEP {
        write(app, at.fade, 0);
        return;
    }

    if read(app, at.page) == NO_PAGE && read(app, at.busy) == 0 && read(app, at.fade) > LAST_STEP {
        if read(app, at.state) == PENDING {
            write(app, at.state, 0);
        }
        if read(app, at.dim) == PENDING {
            write(app, at.dim, 1);
        }
        write(app, at.fade, 0);
        log::info("offline: a screen was left waiting for a page that never came; it is released");
    }
}
