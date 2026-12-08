use std::{
    cmp::Ordering,
    ffi::{CStr, c_void},
    mem, ptr,
    sync::{
        Mutex, MutexGuard, OnceLock, PoisonError,
        atomic::{AtomicI32, AtomicUsize, Ordering as Memory},
    },
    time::{SystemTime, UNIX_EPOCH},
};

use libc::gettid;
use proxy::{Build, cxx::Text, image, log, save::{self, Entry, Moment}};

use crate::common::{boost::{self, Switch}, screen};

const DIALOG_KIND: i32 = 0x24;
const CALL_SLOT: usize = 6 * size_of::<usize>();
const DESTROY: usize = 4;
const DESTROY_DEALLOCATE: usize = 5;
const UNSUPPORTED: &CStr = c"This mod does not support the officers club system.";
const ALREADY: &[u8] = b"nyanko_club_error_already_gold_txt1";
const DAY: u64 = 86_400;
const PERIOD: u64 = 30 * DAY;
const WINDOW: u64 = 3 * DAY;
const WORD: usize = size_of::<usize>();
const ROOT: usize = WORD;
const LEFT: usize = 0;
const RIGHT: usize = WORD;
const KEY: usize = 4 * WORD;
const VALUE: usize = 7 * WORD;
const DEPTH: usize = 64;
const STAMP_CARD: i32 = 5100;

struct Addresses {
    build: &'static str,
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
    texts: usize,
    restart: Restart,
}

struct Restart {
    wipe: usize,
    wipe_head: [u8; 16],
    wipe_length: usize,
    claims: usize,
    stamps: usize,
    date: usize,
    today_set: (usize, &'static [u8]),
    today_get: (usize, [u8; 16]),
    count_set: (usize, &'static [u8]),
    count_get: (usize, [u8; 16]),
}

const TABLE: &[Addresses] = &[
    Addresses {
        build: "11b681f0f4ade956a112e09769917aed4d6c2b0e",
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
        texts: 0xc3_dfd0,
        restart: Restart {
            wipe: 0x86_9350,
            wipe_head: [0x55, 0x48, 0x89, 0xe5, 0x41, 0x56, 0x53, 0x48, 0x83, 0xec, 0x10, 0x48, 0x89, 0xfb, 0x64, 0x48],
            wipe_length: 14,
            claims: 0x30a8,
            stamps: 0x33_3338,
            date: 0xc138,
            today_set: (0x77_6f00, &[0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x53, 0x50, 0x41, 0x89, 0xf4, 0x49, 0x89, 0xfe, 0x48, 0x8b, 0x47, 0x20, 0x48, 0x85, 0xc0, 0x75, 0x1e, 0x4d, 0x8d, 0x6e, 0x20, 0x4d, 0x89, 0xef, 0xeb, 0x2d, 0x66, 0x2e]),
            today_get: (0x77_6fc0, [0x48, 0x8b, 0x4f, 0x20, 0x48, 0x85, 0xc9, 0x74, 0x26, 0x48, 0x83, 0xc7, 0x20, 0x48, 0x89, 0xf8]),
            count_set: (0x77_7000, &[0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x53, 0x50, 0x41, 0x89, 0xf4, 0x49, 0x89, 0xfe, 0x48, 0x8b, 0x47, 0x08, 0x48, 0x85, 0xc0, 0x75, 0x1e, 0x4d, 0x8d, 0x6e, 0x08, 0x4d, 0x89, 0xef, 0xeb, 0x2d, 0x66, 0x2e]),
            count_get: (0x77_70c0, [0x48, 0x8b, 0x57, 0x08, 0x31, 0xc0, 0x48, 0x85, 0xd2, 0x74, 0x39, 0x48, 0x83, 0xc7, 0x08, 0x48]),
        },
    },
    Addresses {
        build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a",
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
        texts: 0xb6_f510,
        restart: Restart {
            wipe: 0x7e_9964,
            wipe_head: [0xff, 0x03, 0x01, 0xd1, 0xfd, 0x7b, 0x01, 0xa9, 0xf5, 0x13, 0x00, 0xf9, 0xf4, 0x4f, 0x03, 0xa9],
            wipe_length: 16,
            claims: 0x30a8,
            stamps: 0x33_3338,
            date: 0xc138,
            today_set: (0x71_2fac, &[0xfd, 0x7b, 0xbc, 0xa9, 0xf8, 0x5f, 0x01, 0xa9, 0xf6, 0x57, 0x02, 0xa9, 0xf4, 0x4f, 0x03, 0xa9, 0xfd, 0x03, 0x00, 0x91, 0xf7, 0x03, 0x00, 0xaa, 0xf3, 0x03, 0x02, 0x2a, 0xf4, 0x03, 0x00, 0xaa, 0xe8, 0x0e, 0x42, 0xf8, 0xf6, 0x03, 0x01, 0x2a]),
            today_get: (0x71_3078, [0x09, 0x0c, 0x42, 0xf8, 0xa9, 0x01, 0x00, 0xb4, 0xe8, 0x03, 0x00, 0xaa, 0x2a, 0x1d, 0x40, 0xb9]),
            count_set: (0x71_30c0, &[0xfd, 0x7b, 0xbc, 0xa9, 0xf8, 0x5f, 0x01, 0xa9, 0xf6, 0x57, 0x02, 0xa9, 0xf4, 0x4f, 0x03, 0xa9, 0xfd, 0x03, 0x00, 0x91, 0xf7, 0x03, 0x00, 0xaa, 0xf3, 0x03, 0x02, 0x2a, 0xf4, 0x03, 0x00, 0xaa, 0xe8, 0x8e, 0x40, 0xf8, 0xf6, 0x03, 0x01, 0x2a]),
            count_get: (0x71_3184, [0x09, 0x8c, 0x40, 0xf8, 0xa9, 0x01, 0x00, 0xb4, 0xe8, 0x03, 0x00, 0xaa, 0x2a, 0x1d, 0x40, 0xb9]),
        },
    },
    Addresses {
        build: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e",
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
        texts: 0xa6_bcd4,
        restart: Restart {
            wipe: 0x71_0fdc,
            wipe_head: [0xf0, 0x48, 0x2d, 0xe9, 0x10, 0xb0, 0x8d, 0xe2, 0x04, 0x8b, 0x2d, 0xed, 0x10, 0xd0, 0x4d, 0xe2],
            wipe_length: 8,
            claims: 0x2024,
            stamps: 0x2c_649c,
            date: 0x6b38,
            today_set: (0x62_7748, &[0xf0, 0x4b, 0x2d, 0xe9, 0x18, 0xb0, 0x8d, 0xe2, 0x00, 0x50, 0xa0, 0xe1, 0x00, 0x90, 0xa0, 0xe1, 0x10, 0x00, 0xb5, 0xe5, 0x02, 0x80, 0xa0, 0xe1, 0x01, 0x60, 0xa0, 0xe1, 0x00, 0x00, 0x50, 0xe3, 0x05, 0x70, 0xa0, 0xe1, 0x04, 0x00, 0x00, 0x1a]),
            today_get: (0x62_7808, [0x00, 0xc0, 0xa0, 0xe1, 0x00, 0x00, 0xa0, 0xe3, 0x10, 0x20, 0xbc, 0xe5, 0x00, 0x00, 0x52, 0xe3]),
            count_set: (0x62_7868, &[0xf0, 0x4b, 0x2d, 0xe9, 0x18, 0xb0, 0x8d, 0xe2, 0x00, 0x50, 0xa0, 0xe1, 0x00, 0x90, 0xa0, 0xe1, 0x04, 0x00, 0xb5, 0xe5, 0x02, 0x80, 0xa0, 0xe1, 0x01, 0x60, 0xa0, 0xe1, 0x00, 0x00, 0x50, 0xe3, 0x05, 0x70, 0xa0, 0xe1, 0x04, 0x00, 0x00, 0x1a]),
            count_get: (0x62_7928, [0x00, 0xc0, 0xa0, 0xe1, 0x00, 0x00, 0xa0, 0xe3, 0x04, 0x20, 0xbc, 0xe5, 0x00, 0x00, 0x52, 0xe3]),
        },
    },
    Addresses {
        build: "5dceb1d1188b0bede090e70987aa823161a08844",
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
        texts: 0xc5_a9fc,
        restart: Restart {
            wipe: 0x85_6470,
            wipe_head: [0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x83, 0xec, 0x1c, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x5b, 0x81],
            wipe_length: 6,
            claims: 0x1fcc,
            stamps: 0x2c_6430,
            date: 0x6ad0,
            today_set: (0x75_5f20, &[0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x83, 0xec, 0x0c, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x5b, 0x81, 0xc3, 0xfa, 0x06, 0x50, 0x00, 0x0f, 0xb6, 0x4d, 0x10, 0x8b, 0x55, 0x08, 0x8b, 0x42, 0x10, 0x85, 0xc0, 0x75, 0x15, 0x8d, 0x7a, 0x10, 0x89, 0xfe]),
            today_get: (0x75_5fe0, [0x53, 0x56, 0x8b, 0x44, 0x24, 0x0c, 0x8b, 0x70, 0x10, 0x85, 0xf6, 0x74, 0x2e, 0x8b, 0x54, 0x24]),
            count_set: (0x75_6030, &[0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x83, 0xec, 0x0c, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x5b, 0x81, 0xc3, 0xea, 0x05, 0x50, 0x00, 0x8b, 0x4d, 0x10, 0x8b, 0x55, 0x08, 0x8b, 0x42, 0x04, 0x85, 0xc0, 0x75, 0x16, 0x8d, 0x7a, 0x04, 0x89, 0xfe, 0xeb]),
            count_get: (0x75_60f0, [0x53, 0x57, 0x56, 0x8b, 0x4c, 0x24, 0x10, 0x8b, 0x71, 0x04, 0x31, 0xc0, 0x85, 0xf6, 0x74, 0x2e]),
        },
    },
];

type Browse = unsafe extern "C" fn(*mut c_void, i32);
type Request = unsafe extern "C" fn(*mut c_void, *mut Function, bool);
type ShowDialog = unsafe extern "C" fn(*mut c_void, *const Text, i32, i32, i32, *mut Function);
type Release = unsafe extern "C" fn(*mut Function);
type Wipe = unsafe extern "C" fn(usize) -> usize;
type CountGet = unsafe extern "C" fn(usize, i32) -> i32;
type CountSet = unsafe extern "C" fn(usize, i32, i32) -> usize;
type TodayGet = unsafe extern "C" fn(usize, i32) -> u8;
type TodaySet = unsafe extern "C" fn(usize, i32, bool) -> usize;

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
    app: usize,
    request: Request,
    noop: usize,
    show_dialog: ShowDialog,
    dialog: usize,
    texts: usize,
}

struct Claims {
    claims: usize,
    stamps: usize,
    date: usize,
    today_set: TodaySet,
    today_get: TodayGet,
    count_set: CountSet,
    count_get: CountGet,
}

struct Card {
    progress: i32,
    count: i32,
    today: bool,
    date: [i32; 3],
}

#[derive(Clone, Copy)]
struct Run {
    count: u32,
    start: u64,
    end: u64,
}

pub(crate) struct Membership {
    pub(super) count: u32,
    pub(super) total: (u64, u64),
    pub(super) now: (u64, u64),
    pub(super) next: Option<(u64, u64)>,
    pub(super) renewable: bool,
}

static GAME: OnceLock<Game> = OnceLock::new();
static MEMBERSHIP: Entry = Entry::new("offline.club");
static CLAIMS: OnceLock<Claims> = OnceLock::new();
static WIPE: AtomicUsize = AtomicUsize::new(0);
static KEEPING: AtomicI32 = AtomicI32::new(0);
static CARD: Mutex<Option<Card>> = Mutex::new(None);

pub(super) fn install(build: &Build) {
    let Some(at) = TABLE.iter().find(|at| at.build == build.id) else {
        log::warn("offline: no Officers' Club addresses for this build; the club button stays as it is");
        return;
    };

    let Some(base) = image::base() else {
        log::warn("offline: the game library's base could not be found; the club button stays as it is");
        return;
    };

    keep(base, &at.restart);

    if !matches(base, at) {
        log::warn("offline: the Officers' Club code does not match; the club button stays as it is");
        return;
    }

    let game = Game {
        app: base + at.app,
        request: unsafe { mem::transmute::<usize, Request>(base + at.request) },
        noop: base + at.noop,
        show_dialog: unsafe { mem::transmute::<usize, ShowDialog>(base + at.show_dialog) },
        dialog: base + at.dialog,
        texts: base + at.texts,
    };

    if GAME.set(game).is_err() {
        return;
    }

    if !image::detour(base, at.browser, &at.browser_head, browse as Browse as usize) {
        log::warn("offline: the Gold Pass button could not be taken over; it opens its page, which buys or renews the Gold Pass");
    }
}

fn keep(base: usize, at: &Restart) {
    let fits = image::holds(base, at.today_set.0, at.today_set.1)
        && image::holds(base, at.today_get.0, &at.today_get.1)
        && image::holds(base, at.count_set.0, at.count_set.1)
        && image::holds(base, at.count_get.0, &at.count_get.1);
    if !fits {
        log::warn("offline: the game's login stamp code does not match; the Restart Pack resets the Gold Pass as the game does");
        return;
    }

    let claims = Claims {
        claims: at.claims,
        stamps: at.stamps,
        date: at.date,
        today_set: unsafe { mem::transmute::<usize, TodaySet>(base + at.today_set.0) },
        today_get: unsafe { mem::transmute::<usize, TodayGet>(base + at.today_get.0) },
        count_set: unsafe { mem::transmute::<usize, CountSet>(base + at.count_set.0) },
        count_get: unsafe { mem::transmute::<usize, CountGet>(base + at.count_get.0) },
    };
    if CLAIMS.set(claims).is_err() {
        return;
    }

    let Some(trampoline) = image::hook(base, at.wipe, &at.wipe_head, at.wipe_length, wipe as Wipe as usize) else {
        log::warn("offline: the game's club reset could not be hooked; the Restart Pack resets the Gold Pass as the game does");
        return;
    };
    WIPE.store(trampoline, Memory::Release);

    if !save::around_restart(restarting) {
        log::warn("offline: the Restart Pack cannot be followed; it resets the Gold Pass as the game does");
    }
}

fn restarting(app: usize, moment: Moment) {
    let Some(claims) = CLAIMS.get() else {
        return;
    };

    match moment {
        Moment::BeforeReset => {
            KEEPING.store(unsafe { gettid() }, Memory::Release);
            *card() = Some(claims.read(app));
        }
        Moment::AfterReset => {
            KEEPING.store(0, Memory::Release);
            let Some(kept) = card().take() else {
                return;
            };
            claims.write(app, &kept);
            log::info(&format!("offline: the Restart Pack keeps the Gold Pass and its stamp card at stamp {}", kept.progress));
        }
    }
}

fn card() -> MutexGuard<'static, Option<Card>> {
    CARD.lock().unwrap_or_else(PoisonError::into_inner)
}

unsafe extern "C" fn wipe(club: usize) -> usize {
    if KEEPING.load(Memory::Acquire) == unsafe { gettid() } {
        return 0;
    }

    let original = WIPE.load(Memory::Acquire);
    if original == 0 {
        log::error("offline: the game reset its club state before the hook was ready; the reset was skipped");
        return 0;
    }

    unsafe { mem::transmute::<usize, Wipe>(original)(club) }
}

impl Claims {
    fn read(&self, app: usize) -> Card {
        Card {
            progress: unsafe { (self.count_get)(app + self.stamps, STAMP_CARD) },
            count: unsafe { (self.count_get)(app + self.claims, STAMP_CARD) },
            today: unsafe { (self.today_get)(app + self.claims, STAMP_CARD) } != 0,
            date: unsafe { ((app + self.date) as *const [i32; 3]).read_unaligned() },
        }
    }

    fn write(&self, app: usize, card: &Card) {
        if card.progress != 0 {
            unsafe { (self.count_set)(app + self.stamps, STAMP_CARD, card.progress) };
        }
        if card.count != 0 {
            unsafe { (self.count_set)(app + self.claims, STAMP_CARD, card.count) };
        }
        if card.today {
            unsafe { (self.today_set)(app + self.claims, STAMP_CARD, true) };
            unsafe { ((app + self.date) as *mut [i32; 3]).write_unaligned(card.date) };
        }
    }
}

unsafe extern "C" fn browse(_: *mut c_void, _: i32) {
    flip();
}

fn matches(base: usize, at: &Addresses) -> bool {
    let word = |offset: usize| unsafe { ((base + offset) as *const usize).read() };

    word(at.noop + CALL_SLOT) == base + at.noop_call
        && word(at.dialog + CALL_SLOT) == base + at.dialog_call
        && image::holds(base, at.request, &at.request_head)
        && image::holds(base, at.show_dialog, &at.show_dialog_head)
}

pub(super) fn flip() {
    let game = GAME.get();

    if !boost::on(Switch::Club) {
        match game {
            Some(game) => notice(game),
            None => log::warn("offline: the club is not allowed by this mod, and its dialog could not be shown"),
        }
        return;
    }

    let at = now();
    let run = MEMBERSHIP.read(Run::decode);

    let bought = match run.filter(|run| at < run.end) {
        None => Run { count: run.map_or(1, |run| run.count.saturating_add(1)), start: at, end: at + PERIOD },
        Some(run) if run.renewable(at) => Run { count: run.count.saturating_add(1), end: run.end + PERIOD, ..run },
        Some(_) => {
            log::info("offline: the Gold Pass is already active; it can be renewed in the last 3 days of its period");
            match game {
                Some(game) => already(game),
                None => log::warn("offline: the Gold Pass is already active, and the game's dialog could not be shown"),
            }
            return;
        }
    };

    MEMBERSHIP.write(&bought.encode());
    log::info(&format!("offline: Gold Pass purchase {} runs until {}", bought.count, bought.end));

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

pub(crate) fn say(text: &CStr) -> bool {
    let Some(game) = GAME.get() else {
        return false;
    };

    let text = Text::long(text.to_bytes());
    show(game, &raw const text);
    true
}

fn notice(game: &Game) {
    let bytes = UNSUPPORTED.to_bytes();
    let text = Text::long(bytes);
    show(game, &raw const text);
}

fn already(game: &Game) {
    match localized(game.texts, ALREADY) {
        Some(text) => show(game, text),
        None => log::warn("offline: the game's text for an active Gold Pass was not found; no dialog is shown"),
    }
}

fn show(game: &Game, text: *const Text) {
    let Some(at) = screen::layout() else {
        log::warn("offline: the application layout is unknown; the club dialog could not be shown");
        return;
    };
    let mut callback = Function { buffer: [game.dialog, 0, 0, 0], call: ptr::null_mut() };
    callback.call = &raw mut callback;

    unsafe { (game.show_dialog)((game.app + at.dialogs) as *mut c_void, text, 0, 0, DIALOG_KIND, &raw mut callback) };
    callback.release();
}

fn localized(map: usize, key: &[u8]) -> Option<*const Text> {
    let mut node = unsafe { ((map + ROOT) as *const usize).read() };

    for _ in 0..DEPTH {
        if node == 0 {
            return None;
        }
        let name = unsafe { &*((node + KEY) as *const Text) }.bytes();
        let side = match key.cmp(name) {
            Ordering::Less => LEFT,
            Ordering::Greater => RIGHT,
            Ordering::Equal => return Some((node + VALUE) as *const Text),
        };
        node = unsafe { ((node + side) as *const usize).read() };
    }

    None
}

pub(super) fn member() -> Option<Membership> {
    let at = now();
    MEMBERSHIP.read(Run::decode).filter(|run| at < run.end && boost::on(Switch::Club)).map(|run| run.at(at))
}

impl Run {
    fn decode(bytes: &[u8]) -> Option<Self> {
        let (count, rest) = bytes.split_first_chunk::<4>()?;
        let (start, end) = rest.split_first_chunk::<8>()?;
        let end: [u8; 8] = end.try_into().ok()?;
        let run = Self { count: u32::from_le_bytes(*count), start: u64::from_le_bytes(*start), end: u64::from_le_bytes(end) };

        (run.count > 0 && run.start < run.end && (run.end - run.start).is_multiple_of(PERIOD)).then_some(run)
    }

    fn encode(&self) -> Vec<u8> {
        [self.count.to_le_bytes().as_slice(), &self.start.to_le_bytes(), &self.end.to_le_bytes()].concat()
    }

    fn current(&self, at: u64) -> (u64, u64) {
        let start = self.start + at.saturating_sub(self.start) / PERIOD * PERIOD;
        (start, start + PERIOD)
    }

    fn renewable(&self, at: u64) -> bool {
        let (_, end) = self.current(at);
        end == self.end && end.saturating_sub(at) <= WINDOW
    }

    fn at(&self, at: u64) -> Membership {
        let now = self.current(at);
        let next = (now.1 < self.end).then_some((now.1, now.1 + PERIOD));
        Membership { count: self.count, total: (self.start, self.end), now, next, renewable: self.renewable(at) }
    }
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_secs())
}
