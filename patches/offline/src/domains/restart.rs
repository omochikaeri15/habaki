use std::{
    ffi::c_void,
    mem, ptr,
    sync::{
        OnceLock,
        atomic::{AtomicBool, AtomicI32, Ordering},
    },
};

use proxy::{Build, cxx::Text, image, log, save::{self, Moment}};

use crate::common::{
    dialog::{CALL_SLOT, Function, localized},
    screen,
};

const SHOP: i32 = 0x15;
const MAILBOX: i32 = 0xd;
const PAGES: [i32; 2] = [SHOP, MAILBOX];
const TITLE: i32 = 0;
const INIT: i32 = -1;
const NONE: i32 = -1;
const KIND: i32 = 4;
const PROMPT: &[u8] = b"restart_overwrite";
const TIMER: usize = 0x28;
const EXIT: usize = 0x38;
const BLOCK: usize = 0x3c;
const BLOCK_SIZE: usize = 0x38;
const SHOP_FLAG: usize = 1;

type ShowDialog = unsafe extern "C" fn(*mut c_void, *const Text, i32, i32, i32, *mut Function);
type Cleanup = unsafe extern "C" fn(usize);
type Settle = unsafe extern "C" fn();

struct Addresses {
    build: &'static str,
    yes_no: usize,
    yes_no_head: &'static [u8],
    overwrite: usize,
    overwrite_call: usize,
    mailbox: usize,
    mailbox_head: &'static [u8],
    input: usize,
    input_head: &'static [u8],
    texts: usize,
    pending: usize,
    tutorial: usize,
    fade: usize,
    back: usize,
    transitions: usize,
}

const TABLE: &[Addresses] = &[
    Addresses {
        build: "11b681f0f4ade956a112e09769917aed4d6c2b0e",
        yes_no: 0x84_c650,
        yes_no_head: &[0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x53, 0x48, 0x81, 0xec, 0x98, 0x00, 0x00, 0x00, 0x4c, 0x89, 0xcb],
        overwrite: 0xc2_5e38,
        overwrite_call: 0xa1_8270,
        mailbox: 0x96_fe30,
        mailbox_head: &[0x48, 0x81, 0xc7, 0xb8, 0x33, 0x33, 0x00, 0xe9, 0x84, 0xf4, 0xff, 0xff],
        input: 0x4f_4420,
        input_head: &[0x55, 0x48, 0x89, 0xe5, 0x53, 0x50, 0xe8, 0x85, 0x46, 0x2e, 0x00, 0xe8, 0x80, 0x46, 0x2e, 0x00, 0xc6, 0x80, 0xb8, 0xf6, 0x32, 0x00, 0x00],
        texts: 0xc3_dfd0,
        pending: 0x1ced,
        tutorial: 0xc170,
        fade: 0x32_dde0,
        back: 0x32_e7b1,
        transitions: 0x32_e7a4,
    },
    Addresses {
        build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a",
        yes_no: 0x7c_fd3c,
        yes_no_head: &[0xff, 0x83, 0x03, 0xd1, 0xfd, 0x7b, 0x08, 0xa9, 0xfb, 0x4b, 0x00, 0xf9, 0xfa, 0x67, 0x0a, 0xa9, 0xf8, 0x5f, 0x0b, 0xa9],
        overwrite: 0xb5_7298,
        overwrite_call: 0x96_587c,
        mailbox: 0x8d_0f18,
        mailbox_head: &[0x08, 0xcc, 0x4c, 0x91, 0x00, 0xe1, 0x0e, 0x91, 0x24, 0xfd, 0xff, 0x17],
        input: 0x4d_97f0,
        input_head: &[0xfd, 0x7b, 0xbe, 0xa9, 0xf3, 0x0b, 0x00, 0xf9, 0xfd, 0x03, 0x00, 0x91, 0x71, 0x2f, 0x0a, 0x94, 0x70, 0x2f, 0x0a, 0x94, 0x08, 0xd7, 0x9e, 0x52],
        texts: 0xb6_f510,
        pending: 0x1ced,
        tutorial: 0xc170,
        fade: 0x32_dde0,
        back: 0x32_e7b1,
        transitions: 0x32_e7a4,
    },
    Addresses {
        build: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e",
        yes_no: 0x6f_2f38,
        yes_no_head: &[0xf0, 0x4f, 0x2d, 0xe9, 0x1c, 0xb0, 0x8d, 0xe2, 0x4c, 0xd0, 0x4d, 0xe2, 0x00, 0x50, 0xa0, 0xe1, 0xd8, 0x03, 0x9f, 0xe5],
        overwrite: 0xa5_fba8,
        overwrite_call: 0x8b_f388,
        mailbox: 0x81_82b0,
        mailbox_head: &[0xdc, 0x14, 0x06, 0xe3, 0x2c, 0x10, 0x40, 0xe3, 0x01, 0x00, 0x80, 0xe0, 0xd0, 0xfc, 0xff, 0xea],
        input: 0x3b_1d18,
        input_head: &[0x70, 0x4c, 0x2d, 0xe9, 0x10, 0xb0, 0x8d, 0xe2, 0x92, 0x32, 0x0b, 0xeb, 0x91, 0x32, 0x0b, 0xeb, 0xa4, 0x19, 0x02, 0xe3],
        texts: 0xa6_bcd4,
        pending: 0x12f1,
        tutorial: 0x6b70,
        fade: 0x2c_10cc,
        back: 0x2c_1a9d,
        transitions: 0x2c_1a90,
    },
    Addresses {
        build: "5dceb1d1188b0bede090e70987aa823161a08844",
        yes_no: 0x83_7460,
        yes_no_head: &[0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x83, 0xec, 0x6c, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x5b, 0x81, 0xc3, 0xba, 0xf1, 0x41, 0x00],
        overwrite: 0xc4_e888,
        overwrite_call: 0xa3_2540,
        mailbox: 0x97_9e60,
        mailbox_head: &[0x55, 0x89, 0xe5, 0x53, 0x50, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x5b, 0x81, 0xc3, 0xbe, 0xc7, 0x2d, 0x00, 0xb8, 0x70, 0x64, 0x2c, 0x00],
        input: 0x49_9c10,
        input_head: &[0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x83, 0xec, 0x0c, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x5b, 0x81, 0xc3, 0x0a, 0xca, 0x7b, 0x00],
        texts: 0xc5_a9fc,
        pending: 0x12a5,
        tutorial: 0x6b04,
        fade: 0x2c_1060,
        back: 0x2c_1a31,
        transitions: 0x2c_1a24,
    },
];

struct Game {
    app: usize,
    show: ShowDialog,
    overwrite: usize,
    mailbox: Cleanup,
    input: Settle,
    texts: usize,
    at: &'static Addresses,
}

static GAME: OnceLock<Game> = OnceLock::new();
static PROMPTED: AtomicI32 = AtomicI32::new(NONE);
static APPLIED: AtomicBool = AtomicBool::new(false);

pub(crate) fn install(build: &Build) {
    let Some(at) = TABLE.iter().find(|at| at.build == build.id) else {
        log::warn("offline: no Restart Pack addresses for this build; its prompt waits for the main menu");
        return;
    };

    let (Some(base), Some(app)) = (image::base(), screen::app()) else {
        log::warn("offline: the game library or application could not be found; the Restart Pack prompt waits for the main menu");
        return;
    };

    let callback = unsafe { ((base + at.overwrite + CALL_SLOT) as *const usize).read() };
    let fits = callback == base + at.overwrite_call && image::holds(base, at.yes_no, at.yes_no_head) && image::holds(base, at.mailbox, at.mailbox_head) && image::holds(base, at.input, at.input_head);
    if !fits {
        log::warn("offline: the game's Restart Pack prompt code does not match; it waits for the main menu");
        return;
    }

    let game = Game {
        app,
        show: unsafe { mem::transmute::<usize, ShowDialog>(base + at.yes_no) },
        overwrite: base + at.overwrite,
        mailbox: unsafe { mem::transmute::<usize, Cleanup>(base + at.mailbox) },
        input: unsafe { mem::transmute::<usize, Settle>(base + at.input) },
        texts: base + at.texts,
        at,
    };

    if GAME.set(game).is_err() || !save::around_restart(applied) {
        log::warn("offline: the Restart Pack prompt could not be set up; it waits for the main menu");
    }
}

fn applied(_: usize, moment: Moment) {
    if matches!(moment, Moment::AfterReset) && PROMPTED.load(Ordering::Acquire) != NONE {
        APPLIED.store(true, Ordering::Release);
    }
}

fn byte(game: &Game, offset: usize) -> u8 {
    unsafe { ((game.app + offset) as *const u8).read() }
}

pub(crate) fn offer() {
    let Some(game) = GAME.get() else {
        return;
    };

    let prompted = PROMPTED.load(Ordering::Acquire);
    if prompted != NONE {
        follow(game, prompted);
        return;
    }

    let waiting = unsafe { ((game.app + game.at.pending) as *const i8).read() } > 0;
    let tutored = unsafe { ((game.app + game.at.tutorial) as *const i32).read() } != 0;
    if !waiting || !tutored || byte(game, game.at.fade) != 0 || byte(game, game.at.back) != 0 || !save::restart_hooked() {
        return;
    }

    let Some(page) = screen::settled(&PAGES) else {
        return;
    };

    let (Some(text), Some(at)) = (localized(game.texts, PROMPT), screen::layout()) else {
        return;
    };

    let mut callback = Function { buffer: [game.overwrite, game.app, 0, 0], call: ptr::null_mut() };
    callback.call = &raw mut callback;
    unsafe { (game.show)((game.app + at.dialogs) as *mut c_void, text, 0, 0, KIND, &raw mut callback) };
    callback.release();

    PROMPTED.store(page, Ordering::Release);
}

fn follow(game: &Game, page: i32) {
    if APPLIED.swap(false, Ordering::AcqRel) {
        PROMPTED.store(NONE, Ordering::Release);
        leave(game, page);
        return;
    }

    if screen::dialog_open() {
        unsafe { ((game.app + game.at.back) as *mut u8).write(0) };
        return;
    }

    PROMPTED.store(NONE, Ordering::Release);
}

fn leave(game: &Game, page: i32) {
    let Some(at) = screen::layout().filter(|_| screen::on_page(page)) else {
        log::warn("offline: the Restart Pack was applied after its page changed; the player stays where they are");
        return;
    };

    if page == MAILBOX {
        unsafe { (game.mailbox)(game.app) };
    }

    let menu = game.app + at.menu;
    unsafe {
        (menu as *mut i32).write(TITLE);
        ((game.app + at.phase) as *mut i32).write(INIT);
        ((menu + TIMER) as *mut i32).write(0);
        ptr::write_bytes((menu + BLOCK) as *mut u8, 0, BLOCK_SIZE);
    }

    if page == SHOP {
        unsafe {
            ((menu + EXIT) as *mut i32).write(0);
            ((game.app + game.at.transitions + SHOP_FLAG) as *mut u8).write(0);
        }
    }

    unsafe { (game.input)() };
    log::info(if page == SHOP { "offline: the Restart Pack was applied from the item shop; back to the main menu" } else { "offline: the Restart Pack was applied from the mailbox; back to the main menu" });
}
