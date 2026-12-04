use std::{
    ffi::{CStr, c_void},
    fs, mem, ptr,
    sync::{
        OnceLock,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};

use proxy::{Build, cxx::Text, image, jni::{Env, Object}, log, slots};

use super::{boost::{self, Boost}, screen};

const RELEASED: i32 = 4;
const DIALOG_KIND: i32 = 0x24;
const CALL_SLOT: usize = 6 * size_of::<usize>();
const DESTROY: usize = 4;
const DESTROY_DEALLOCATE: usize = 5;
const UNSUPPORTED: &CStr = c"This mod does not support the officers club system.";
const STATE: &str = "offline-club";
const END: u64 = 2_145_916_800;

struct Addresses {
    build: &'static str,
    join_slot: usize,
    join: usize,
    app: usize,
    request: usize,
    request_head: [u8; 16],
    noop: usize,
    noop_call: usize,
    show_dialog: usize,
    show_dialog_head: [u8; 16],
    dialog: usize,
    dialog_call: usize,
    browser: usize,
    browser_head: [u8; 16],
}

const TABLE: &[Addresses] = &[
    Addresses {
        build: "11b681f0f4ade956a112e09769917aed4d6c2b0e",
        join_slot: 0xc1_f370,
        join: 0x86_c1c0,
        app: 0xc4_1340,
        request: 0x86_8ce0,
        request_head: [0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x53, 0x48, 0x81, 0xec],
        noop: 0xbf_f578,
        noop_call: 0x33_79a0,
        show_dialog: 0x84_bcc0,
        show_dialog_head: [0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x53, 0x48, 0x81, 0xec],
        dialog: 0xc1_f3b0,
        dialog_call: 0x86_c450,
        browser: 0x86_89a0,
        browser_head: [0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x53, 0x48, 0x81, 0xec, 0xc8, 0x00, 0x00, 0x00],
    },
    Addresses {
        build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a",
        join_slot: 0xb5_07d0,
        join: 0x7e_c704,
        app: 0xb7_2950,
        request: 0x7e_9374,
        request_head: [0xff, 0x83, 0x05, 0xd1, 0xfd, 0x7b, 0x11, 0xa9, 0xfc, 0x93, 0x00, 0xf9, 0xf8, 0x5f, 0x13, 0xa9],
        noop: 0xb3_09d8,
        noop_call: 0x33_703c,
        show_dialog: 0x7c_f4b8,
        show_dialog_head: [0xff, 0x83, 0x03, 0xd1, 0xfd, 0x7b, 0x08, 0xa9, 0xfb, 0x4b, 0x00, 0xf9, 0xfa, 0x67, 0x0a, 0xa9],
        dialog: 0xb5_0810,
        dialog_call: 0x7e_c9b0,
        browser: 0x7e_908c,
        browser_head: [0xff, 0x03, 0x04, 0xd1, 0xfd, 0x7b, 0x0d, 0xa9, 0xf6, 0x57, 0x0e, 0xa9, 0xf4, 0x4f, 0x0f, 0xa9],
    },
    Addresses {
        build: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e",
        join_slot: 0xa5_c644,
        join: 0x71_4370,
        app: 0xa6_dde0,
        request: 0x71_0980,
        request_head: [0xf0, 0x4f, 0x2d, 0xe9, 0x1c, 0xb0, 0x8d, 0xe2, 0x84, 0xd0, 0x4d, 0xe2, 0x00, 0x50, 0xa0, 0xe1],
        noop: 0xa4_c6c4,
        noop_call: 0x1f_283c,
        show_dialog: 0x6f_270c,
        show_dialog_head: [0xf0, 0x4f, 0x2d, 0xe9, 0x1c, 0xb0, 0x8d, 0xe2, 0x4c, 0xd0, 0x4d, 0xe2, 0x00, 0x50, 0xa0, 0xe1],
        dialog: 0xa5_c664,
        dialog_call: 0x71_4678,
        browser: 0x71_0620,
        browser_head: [0xf0, 0x48, 0x2d, 0xe9, 0x10, 0xb0, 0x8d, 0xe2, 0x70, 0xd0, 0x4d, 0xe2, 0x00, 0x40, 0xa0, 0xe1],
    },
    Addresses {
        build: "5dceb1d1188b0bede090e70987aa823161a08844",
        join_slot: 0xc4_b324,
        join: 0x85_9a80,
        app: 0xc5_ca80,
        request: 0x85_5d40,
        request_head: [0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x81, 0xec, 0x9c, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00],
        noop: 0xc3_b3a4,
        noop_call: 0x2c_0b70,
        show_dialog: 0x83_6be0,
        show_dialog_head: [0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x83, 0xec, 0x6c, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x5b, 0x81],
        dialog: 0xc4_b344,
        dialog_call: 0x85_9dd0,
        browser: 0x85_5a50,
        browser_head: [0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x83, 0xec, 0x7c, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x5b, 0x81],
    },
];

type Join = unsafe extern "C" fn(*mut c_void, *mut c_void, *const i32);
type Browse = unsafe extern "C" fn(*mut c_void, i32);
type Request = unsafe extern "C" fn(*mut c_void, *mut Function, bool);
type ShowDialog = unsafe extern "C" fn(*mut c_void, *const Text, i32, i32, i32, *mut Function);
type Release = unsafe extern "C" fn(*mut Function);

#[repr(C)]
struct Function {
    buffer: [usize; 4],
    call: *mut Function,
}

impl Function {
    fn release(&mut self) {
        let call = self.call;

        let (target, slot) = match call {
            _ if call.is_null() => return,
            _ if ptr::eq(call, self) => (call, DESTROY),
            _ => (call, DESTROY_DEALLOCATE),
        };

        let release = unsafe { mem::transmute::<usize, Release>(*target.cast::<*const usize>().read().add(slot)) };
        unsafe { release(target) };
    }
}

struct Game {
    join: Join,
    app: usize,
    request: Request,
    noop: usize,
    show_dialog: ShowDialog,
    dialog: usize,
}

static GAME: OnceLock<Game> = OnceLock::new();
static STATE_PATH: OnceLock<String> = OnceLock::new();
static MEMBER: AtomicBool = AtomicBool::new(false);
static START: AtomicU64 = AtomicU64::new(0);

pub(crate) fn install(build: &Build) {
    let Some(at) = TABLE.iter().find(|at| at.build == build.id) else {
        log::warn("offline: no Officers' Club addresses for this build; the club button stays as it is");
        return;
    };

    let Some(base) = image::base() else {
        log::warn("offline: the game library's base could not be found; the club button stays as it is");
        return;
    };

    if !matches(base, at) {
        log::warn("offline: the Officers' Club code does not match; the club button stays as it is");
        return;
    }

    let game = Game {
        join: unsafe { mem::transmute::<usize, Join>(base + at.join) },
        app: base + at.app,
        request: unsafe { mem::transmute::<usize, Request>(base + at.request) },
        noop: base + at.noop,
        show_dialog: unsafe { mem::transmute::<usize, ShowDialog>(base + at.show_dialog) },
        dialog: base + at.dialog,
    };

    if GAME.set(game).is_err() {
        return;
    }

    if !slots::write((base + at.join_slot) as *mut *const c_void, join as Join as *const c_void) {
        log::warn("offline: the club button could not be taken over");
    }

    if !image::detour(base, at.browser, &at.browser_head, browse as Browse as usize) {
        log::warn("offline: the Gold Pass button could not be taken over; it opens its page, which flips the club");
    }
}

unsafe extern "C" fn browse(_: *mut c_void, _: i32) {
    flip();
}

fn matches(base: usize, at: &Addresses) -> bool {
    let word = |offset: usize| unsafe { ((base + offset) as *const usize).read() };

    word(at.join_slot) == base + at.join
        && word(at.noop + CALL_SLOT) == base + at.noop_call
        && word(at.dialog + CALL_SLOT) == base + at.dialog_call
        && image::holds(base, at.request, &at.request_head)
        && image::holds(base, at.show_dialog, &at.show_dialog_head)
}

unsafe extern "C" fn join(this: *mut c_void, button: *mut c_void, state: *const i32) {
    let Some(game) = GAME.get() else {
        return;
    };

    if unsafe { state.read() } != RELEASED {
        return unsafe { (game.join)(this, button, state) };
    }

    if !boost::on(Boost::Club) {
        notice(game);
        return;
    }

    toggle();
    refresh(game);
}

pub(crate) fn flip() {
    let game = GAME.get();

    if !boost::on(Boost::Club) {
        match game {
            Some(game) => notice(game),
            None => log::warn("offline: the club is not allowed by this mod, and its dialog could not be shown"),
        }
        return;
    }

    toggle();

    match game {
        Some(game) => refresh(game),
        None => log::warn("offline: the club state could not be refreshed; it shows after a restart"),
    }
}

fn refresh(game: &Game) {
    let Some(at) = screen::layout() else {
        log::warn("offline: the application layout is unknown; the club state shows after a restart");
        return;
    };
    let mut callback = Function { buffer: [game.noop, 0, 0, 0], call: ptr::null_mut() };
    callback.call = &raw mut callback;

    unsafe { (game.request)((game.app + at.club) as *mut c_void, &raw mut callback, false) };
    callback.release();
}

fn notice(game: &Game) {
    let Some(at) = screen::layout() else {
        log::warn("offline: the application layout is unknown; the club dialog could not be shown");
        return;
    };
    let bytes = UNSUPPORTED.to_bytes();
    let text = Text::long(bytes);
    let mut callback = Function { buffer: [game.dialog, 0, 0, 0], call: ptr::null_mut() };
    callback.call = &raw mut callback;

    unsafe { (game.show_dialog)((game.app + at.dialogs) as *mut c_void, &raw const text, 0, 0, DIALOG_KIND, &raw mut callback) };
    callback.release();
}

fn toggle() {
    let member = !MEMBER.load(Ordering::Acquire);
    let start = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_secs());

    MEMBER.store(member, Ordering::Release);
    START.store(start, Ordering::Release);
    log::info(if member { "offline: Officers' Club switched on" } else { "offline: Officers' Club switched off" });

    let Some(path) = STATE_PATH.get() else {
        log::warn("offline: the club state could not be saved: no files folder");
        return;
    };

    let saved = if member { fs::write(path, start.to_string()) } else { fs::remove_file(path) };

    if let Err(err) = saved {
        log::warn(&format!("offline: the club state could not be saved: {err}"));
    }
}

pub(crate) fn attach(env: Env, activity: Object) {
    if STATE_PATH.get().is_some() || !env.push_frame(4) {
        return;
    }

    let folder = env.files_dir(activity);
    env.pop_frame();

    let Some(folder) = folder else {
        log::warn("offline: the app's files folder could not be read; the club state will not persist");
        return;
    };

    let path = format!("{folder}/{STATE}");

    if let Some(start) = fs::read_to_string(&path).ok().and_then(|text| text.trim().parse().ok()) {
        MEMBER.store(true, Ordering::Release);
        START.store(start, Ordering::Release);
    }

    if STATE_PATH.set(path).is_err() {
        log::warn("offline: the club state was attached twice");
    }
}

pub(crate) fn member() -> Option<(u64, u64)> {
    (MEMBER.load(Ordering::Acquire) && boost::on(Boost::Club)).then(|| (START.load(Ordering::Acquire).min(END - 1), END))
}
