use std::{
    ffi::c_void,
    mem, ptr,
    sync::{
        OnceLock,
        atomic::{AtomicBool, AtomicI32, Ordering},
    },
};

use proxy::{Build, cxx::Text, image, log, save};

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
const DIALOG: i32 = 4;
const PROMPT: &[u8] = b"restart_overwrite";
const REFLECT: &[u8] = b"restart_reflect";
const CLOSED: i32 = 5;
const YES: i32 = 0;
const TARGET: usize = 4;
const TITLE_PAGE: usize = 0xc;
const TIMER: usize = 0x28;
const EXIT: usize = 0x38;
const BLOCK: usize = 0x3c;
const BLOCK_SIZE: usize = 0x38;
const FADED_IN: usize = 0x2f08;
const KIND: usize = 8;
const SPLASH: usize = 0x14;
const SHOP_FLAG: usize = 1;
const TO_TITLE: i32 = 5;
const BLACK: i32 = 0;

type ShowDialog = unsafe extern "C" fn(*mut c_void, *const Text, i32, i32, i32, *mut Function) -> *mut c_void;
type BackButton = unsafe extern "C" fn(*mut c_void, i32) -> *mut c_void;
type Apply = unsafe extern "C" fn(usize);
type Answer = unsafe extern "C" fn(*mut usize, *mut c_void, *mut i32, *mut i32);
type Settle = unsafe extern "C" fn();

struct Addresses {
    build: &'static str,
    yes_no: usize,
    yes_no_head: &'static [u8],
    overwrite: usize,
    overwrite_call: usize,
    one_button: usize,
    one_button_head: &'static [u8],
    back_button: usize,
    back_button_head: &'static [u8],
    reflect: usize,
    reflect_call: usize,
    apply: usize,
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
        one_button: 0x84_c1a0,
        one_button_head: &[0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x53, 0x48, 0x81, 0xec, 0x98, 0x00, 0x00, 0x00, 0x4c, 0x89, 0xcb, 0x44, 0x89, 0x85, 0x50, 0xff, 0xff, 0xff],
        back_button: 0x84_ab50,
        back_button_head: &[0x48, 0x89, 0xf8, 0x89, 0xb7, 0xac, 0x00, 0x00, 0x00, 0xc3],
        reflect: 0xc2_5ea8,
        reflect_call: 0xa1_8520,
        apply: 0xa1_2f70,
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
        one_button: 0x7c_f918,
        one_button_head: &[0xff, 0x83, 0x03, 0xd1, 0xfd, 0x7b, 0x08, 0xa9, 0xfb, 0x4b, 0x00, 0xf9, 0xfa, 0x67, 0x0a, 0xa9, 0xf8, 0x5f, 0x0b, 0xa9, 0xf6, 0x57, 0x0c, 0xa9, 0xf4, 0x4f, 0x0d, 0xa9],
        back_button: 0x7c_e4d4,
        back_button_head: &[0x01, 0xac, 0x00, 0xb9, 0xc0, 0x03, 0x5f, 0xd6],
        reflect: 0xb5_7308,
        reflect_call: 0x96_5b30,
        apply: 0x96_0dc8,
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
        one_button: 0x6f_2b40,
        one_button_head: &[0xf0, 0x4f, 0x2d, 0xe9, 0x1c, 0xb0, 0x8d, 0xe2, 0x4c, 0xd0, 0x4d, 0xe2, 0x00, 0x50, 0xa0, 0xe1, 0xd8, 0x03, 0x9f, 0xe5, 0x03, 0x60, 0xa0, 0xe1],
        back_button: 0x6f_1554,
        back_button_head: &[0x84, 0x10, 0x80, 0xe5, 0x1e, 0xff, 0x2f, 0xe1],
        reflect: 0xa5_fbe0,
        reflect_call: 0x8b_f674,
        apply: 0x8b_9764,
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
        one_button: 0x83_7040,
        one_button_head: &[0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x83, 0xec, 0x6c, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x5b, 0x81, 0xc3, 0xda, 0xf5, 0x41, 0x00, 0x8b, 0x7d, 0x1c],
        back_button: 0x83_5a20,
        back_button_head: &[0x8b, 0x4c, 0x24, 0x08, 0x8b, 0x44, 0x24, 0x04, 0x89, 0x88, 0x84, 0x00, 0x00, 0x00, 0xc3],
        reflect: 0xc4_e8c0,
        reflect_call: 0xa3_28a0,
        apply: 0xa2_c590,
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
    yes_no: ShowDialog,
    one_button: ShowDialog,
    back_button: BackButton,
    overwrite: usize,
    answer: Answer,
    reflect: usize,
    apply: Apply,
    input: Settle,
    texts: usize,
    at: &'static Addresses,
}

#[repr(C)]
struct Callback {
    slots: *const Slots,
    app: usize,
}

#[repr(C)]
struct Slots {
    drop: unsafe extern "C" fn(*mut Callback),
    delete: unsafe extern "C" fn(*mut Callback),
    clone: unsafe extern "C" fn(*const Callback) -> *mut Callback,
    clone_into: unsafe extern "C" fn(*const Callback, *mut Callback),
    destroy: unsafe extern "C" fn(*mut Callback),
    destroy_deallocate: unsafe extern "C" fn(*mut Callback),
    call: unsafe extern "C" fn(*mut Callback, *mut c_void, *mut i32, *mut i32),
    target: unsafe extern "C" fn(*const Callback, *const c_void) -> *const c_void,
    target_type: unsafe extern "C" fn(*const Callback) -> *const c_void,
}

#[repr(C)]
struct Vtable {
    top: usize,
    rtti: usize,
    slots: Slots,
}

static VTABLE: Vtable = Vtable {
    top: 0,
    rtti: 0,
    slots: Slots { drop: keep, delete: release, clone, clone_into, destroy: keep, destroy_deallocate: release, call: answer, target, target_type },
};

static GAME: OnceLock<Game> = OnceLock::new();
static PROMPTED: AtomicI32 = AtomicI32::new(NONE);
static APPLIED: AtomicBool = AtomicBool::new(false);
static FADING: AtomicI32 = AtomicI32::new(NONE);
static PENDING_REFLECT: AtomicBool = AtomicBool::new(false);
static COVERED: AtomicBool = AtomicBool::new(false);

pub(crate) fn install(build: &Build) {
    let Some(at) = TABLE.iter().find(|at| at.build == build.id) else {
        log::warn("offline: no Restart Pack addresses for this build; its prompt waits for the main menu");
        return;
    };

    let (Some(base), Some(app)) = (image::base(), screen::app()) else {
        log::warn("offline: the game library or application could not be found; the Restart Pack prompt waits for the main menu");
        return;
    };

    let slot = |vtable: usize| unsafe { ((base + vtable + CALL_SLOT) as *const usize).read() };
    let fits = slot(at.overwrite) == base + at.overwrite_call
        && slot(at.reflect) == base + at.reflect_call
        && image::holds(base, at.yes_no, at.yes_no_head)
        && image::holds(base, at.one_button, at.one_button_head)
        && image::holds(base, at.back_button, at.back_button_head)
        && image::holds(base, at.input, at.input_head);
    if !fits {
        log::warn("offline: the game's Restart Pack prompt code does not match; it waits for the main menu");
        return;
    }

    let game = Game {
        app,
        yes_no: unsafe { mem::transmute::<usize, ShowDialog>(base + at.yes_no) },
        one_button: unsafe { mem::transmute::<usize, ShowDialog>(base + at.one_button) },
        back_button: unsafe { mem::transmute::<usize, BackButton>(base + at.back_button) },
        overwrite: base + at.overwrite,
        answer: unsafe { mem::transmute::<usize, Answer>(base + at.overwrite_call) },
        reflect: base + at.reflect,
        apply: unsafe { mem::transmute::<usize, Apply>(base + at.apply) },
        input: unsafe { mem::transmute::<usize, Settle>(base + at.input) },
        texts: base + at.texts,
        at,
    };

    if GAME.set(game).is_err() {
        log::warn("offline: the Restart Pack prompt was set up twice");
    }
}

unsafe extern "C" fn keep(_: *mut Callback) {}

unsafe extern "C" fn release(this: *mut Callback) {
    unsafe { libc::free(this.cast()) };
}

unsafe extern "C" fn clone(this: *const Callback) -> *mut Callback {
    let copy = unsafe { libc::malloc(size_of::<Callback>()) }.cast::<Callback>();
    if !copy.is_null() {
        unsafe { clone_into(this, copy) };
    }
    copy
}

unsafe extern "C" fn clone_into(this: *const Callback, into: *mut Callback) {
    unsafe { into.write(Callback { slots: &raw const VTABLE.slots, app: (*this).app }) };
}

unsafe extern "C" fn target(_: *const Callback, _: *const c_void) -> *const c_void {
    ptr::null()
}

unsafe extern "C" fn target_type(_: *const Callback) -> *const c_void {
    ptr::null()
}

unsafe extern "C" fn answer(this: *mut Callback, dialog: *mut c_void, state: *mut i32, button: *mut i32) {
    let Some(game) = GAME.get() else {
        return;
    };
    let app = unsafe { (*this).app };

    if unsafe { *state == CLOSED && *button == YES } {
        unsafe { (game.apply)(app) };
        APPLIED.store(true, Ordering::Release);
        PENDING_REFLECT.store(true, Ordering::Release);
        return;
    }

    let mut lambda = [game.overwrite, app];
    unsafe { (game.answer)(lambda.as_mut_ptr(), dialog, state, button) };
}

fn byte(game: &Game, offset: usize) -> u8 {
    unsafe { ((game.app + offset) as *const u8).read() }
}

pub(crate) fn offer() {
    let Some(game) = GAME.get() else {
        return;
    };
    COVERED.store(screen::covered(), Ordering::Release);

    let prompted = PROMPTED.load(Ordering::Acquire);
    if prompted != NONE {
        follow(game, prompted);
        return;
    }

    if PENDING_REFLECT.load(Ordering::Acquire) {
        reflect(game);
        return;
    }

    prompt(game);
}

fn prompt(game: &Game) {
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

    let mut callback = Function { buffer: [(&raw const VTABLE.slots) as usize, game.app, 0, 0], call: ptr::null_mut() };
    callback.call = &raw mut callback;
    unsafe { (game.yes_no)((game.app + at.dialogs) as *mut c_void, text, 0, 0, DIALOG, &raw mut callback) };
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

fn reflect(game: &Game) {
    if FADING.load(Ordering::Acquire) != NONE || byte(game, game.at.fade) != 0 || screen::settled(&[TITLE]).is_none() {
        return;
    }
    show_reflect(game);
}

fn show_reflect(game: &Game) {
    PENDING_REFLECT.store(false, Ordering::Release);

    let (Some(text), Some(at)) = (localized(game.texts, REFLECT), screen::layout()) else {
        return;
    };

    let mut callback = Function { buffer: [game.reflect, game.app, 0, 0], call: ptr::null_mut() };
    callback.call = &raw mut callback;
    let dialog = unsafe { (game.one_button)((game.app + at.dialogs) as *mut c_void, text, 0, 0, DIALOG, &raw mut callback) };
    if !dialog.is_null() {
        unsafe { (game.back_button)(dialog, 0) };
    }
    callback.release();
}

fn leave(game: &Game, page: i32) {
    let Some(at) = screen::layout().filter(|_| screen::on_page(page)) else {
        log::warn("offline: the Restart Pack was applied after its page changed; the player stays where they are");
        return;
    };

    let menu = game.app + at.menu;
    unsafe {
        if page == MAILBOX {
            ((game.app + game.at.back) as *mut u8).write(1);
        }
        ((game.app + game.at.fade) as *mut u8).write(1);
        ((game.app + game.at.fade + KIND) as *mut i32).write(BLACK);
        ((menu + TARGET) as *mut i32).write(TO_TITLE);
    }

    FADING.store(page, Ordering::Release);
    log::info(if page == SHOP { "offline: the Restart Pack was applied from the item shop; fading to the main menu" } else { "offline: the Restart Pack was applied from the mailbox; fading to the main menu" });
}

pub(crate) fn before_draw() {
    let Some(game) = GAME.get() else {
        return;
    };

    if COVERED.load(Ordering::Acquire) && PROMPTED.load(Ordering::Acquire) == NONE && FADING.load(Ordering::Acquire) == NONE && !PENDING_REFLECT.load(Ordering::Acquire) {
        prompt(game);
    }
}

pub(crate) fn settle() {
    COVERED.store(false, Ordering::Release);
    let Some(game) = GAME.get().filter(|_| FADING.load(Ordering::Acquire) != NONE) else {
        return;
    };

    if byte(game, game.at.fade) != 0 {
        return;
    }

    if FADING.swap(NONE, Ordering::AcqRel) == SHOP {
        switch(game);
    }

    if PENDING_REFLECT.load(Ordering::Acquire) && screen::on_page(TITLE) {
        show_reflect(game);
    }
}

fn switch(game: &Game) {
    let Some(at) = screen::layout().filter(|_| screen::on_page(SHOP)) else {
        log::warn("offline: the item shop was left before its fade ended; the player stays where they are");
        return;
    };

    let menu = game.app + at.menu;
    unsafe {
        (menu as *mut i32).write(TITLE);
        ((game.app + at.phase) as *mut i32).write(INIT);
        ((menu + TITLE_PAGE) as *mut i32).write(0);
        ((menu + TIMER) as *mut i32).write(0);
        ((menu + EXIT) as *mut i32).write(0);
        ptr::write_bytes((menu + BLOCK) as *mut u8, 0, BLOCK_SIZE);
        ((menu + FADED_IN) as *mut u8).write(1);
        ((game.app + game.at.fade + SPLASH) as *mut i32).write(0);
        ((game.app + game.at.transitions + SHOP_FLAG) as *mut u8).write(0);
        (game.input)();
    }
}
