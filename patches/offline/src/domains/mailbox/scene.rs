use std::{
    ffi::c_void,
    mem, str,
    sync::{
        Mutex, OnceLock, PoisonError,
        atomic::{AtomicU8, AtomicUsize, Ordering},
    },
};

use proxy::{Build, cxx::Text, image, log, packs};

use crate::{LANGUAGES, common::screen};

use super::gifts;

pub(super) const ROWS: usize = 0x113;
pub(super) const ROW: usize = 0x40;
pub(super) const CAT: u32 = 0x46;
pub(super) const BAG: u32 = 0x47;
const CATEGORY: usize = 0x4;
const INDEX: usize = 0x8;
const PICTURE: usize = 0x18;
const UNSET: i32 = -1;
const MEDAL: i32 = 11;
const ITEMS: &str = "Gatyaitembuy.csv";
const PICTURE_COLUMN: usize = 11;
const PICTURE_NAME: &str = "imgID";
const LOUD: u8 = 0;
const HUSHED: u8 = 1;
const STUCK: u8 = 2;

struct Hook {
    offset: usize,
    head: &'static [u8],
    length: usize,
}

struct Quiet {
    offset: usize,
    expected: &'static [u8],
    replacement: &'static [u8],
}

struct Addresses {
    build: &'static str,
    setup: Hook,
    check: Hook,
    claim: Quiet,
    list: Quiet,
    pages: Quiet,
    code: usize,
    failed: usize,
}

struct Fields {
    code: usize,
    failed: usize,
}

const TABLE: &[Addresses] = &[
    Addresses {
        build: "11b681f0f4ade956a112e09769917aed4d6c2b0e",
        setup: Hook { offset: 0x96_bda0, head: &[0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x53, 0x48, 0x81, 0xec, 0xd8, 0x02, 0x00, 0x00], length: 20 },
        check: Hook { offset: 0x96_eda0, head: &[0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x53, 0x48, 0x81, 0xec, 0xd0, 0x00, 0x00, 0x00], length: 18 },
        claim: Quiet { offset: 0x96_ba87, expected: &[0xe8, 0x34, 0x02, 0xee, 0xff], replacement: &[0x0f, 0x1f, 0x44, 0x00, 0x00] },
        list: Quiet { offset: 0x96_ef1f, expected: &[0xe8, 0x9c, 0xcd, 0xed, 0xff], replacement: &[0x0f, 0x1f, 0x44, 0x00, 0x00] },
        pages: Quiet { offset: 0x96_fd00, expected: &[0x01, 0xd1, 0xff, 0xc1, 0x89, 0x8b, 0x2c, 0x1d, 0x33, 0x00], replacement: &[0x01, 0xd1, 0x66, 0x90, 0x89, 0x8b, 0x2c, 0x1d, 0x33, 0x00] },
        code: 0x50,
        failed: 0x1dc,
    },
    Addresses {
        build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a",
        setup: Hook { offset: 0x8c_d7c0, head: &[0xfd, 0x7b, 0xba, 0xa9, 0xfc, 0x6f, 0x01, 0xa9, 0xfa, 0x67, 0x02, 0xa9, 0xf8, 0x5f, 0x03, 0xa9], length: 16 },
        check: Hook { offset: 0x8c_ff1c, head: &[0xff, 0x03, 0x04, 0xd1, 0xfd, 0x7b, 0x0d, 0xa9, 0xf6, 0x57, 0x0e, 0xa9, 0xf4, 0x4f, 0x0f, 0xa9], length: 16 },
        claim: Quiet { offset: 0x8c_d528, expected: &[0xe4, 0x07, 0xfc, 0x97], replacement: &[0x1f, 0x20, 0x03, 0xd5] },
        list: Quiet { offset: 0x8d_007c, expected: &[0x0f, 0xfd, 0xfb, 0x97], replacement: &[0x1f, 0x20, 0x03, 0xd5] },
        pages: Quiet { offset: 0x8d_0df4, expected: &[0x08, 0x05, 0x00, 0x11, 0x78, 0x06, 0xa0, 0x72, 0xe8, 0xd2, 0x09, 0xb8], replacement: &[0x1f, 0x20, 0x03, 0xd5, 0x78, 0x06, 0xa0, 0x72, 0xe8, 0xd2, 0x09, 0xb8] },
        code: 0x50,
        failed: 0x1dc,
    },
    Addresses {
        build: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e",
        setup: Hook { offset: 0x81_4804, head: &[0xf0, 0x4f, 0x2d, 0xe9, 0x1c, 0xb0, 0x8d, 0xe2], length: 8 },
        check: Hook { offset: 0x81_70f4, head: &[0xf0, 0x48, 0x2d, 0xe9, 0x10, 0xb0, 0x8d, 0xe2], length: 8 },
        claim: Quiet { offset: 0x81_44dc, expected: &[0x8a, 0x78, 0xfb, 0xeb], replacement: &[0x00, 0xf0, 0x20, 0xe3] },
        list: Quiet { offset: 0x81_729c, expected: &[0x1a, 0x6d, 0xfb, 0xeb], replacement: &[0x00, 0xf0, 0x20, 0xe3] },
        pages: Quiet { offset: 0x81_8158, expected: &[0x01, 0x00, 0x80, 0xe2, 0x9d, 0x00, 0x86, 0xe5], replacement: &[0x00, 0xf0, 0x20, 0xe3, 0x9d, 0x00, 0x86, 0xe5] },
        code: 0x28,
        failed: 0x16c,
    },
    Addresses {
        build: "5dceb1d1188b0bede090e70987aa823161a08844",
        setup: Hook { offset: 0x97_5d60, head: &[0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x81, 0xec, 0xbc, 0x01, 0x00, 0x00], length: 12 },
        check: Hook { offset: 0x97_8de0, head: &[0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x81, 0xec, 0x8c, 0x00, 0x00, 0x00], length: 12 },
        claim: Quiet { offset: 0x97_5aa3, expected: &[0xe8, 0x38, 0x11, 0xec, 0xff], replacement: &[0x0f, 0x1f, 0x44, 0x00, 0x00] },
        list: Quiet { offset: 0x97_8f64, expected: &[0xe8, 0x77, 0xdc, 0xeb, 0xff], replacement: &[0x0f, 0x1f, 0x44, 0x00, 0x00] },
        pages: Quiet { offset: 0x97_9d34, expected: &[0x01, 0xd0, 0x40, 0x89, 0x86, 0x70, 0x4f, 0x2c, 0x00], replacement: &[0x01, 0xd0, 0x90, 0x89, 0x86, 0x70, 0x4f, 0x2c, 0x00] },
        code: 0x28,
        failed: 0x160,
    },
];

type Setup = unsafe extern "C" fn(*mut c_void);
type Check = unsafe extern "C" fn(*mut c_void, *mut c_void) -> usize;

static SETUP: AtomicUsize = AtomicUsize::new(0);
static CHECK: AtomicUsize = AtomicUsize::new(0);
static LIST: OnceLock<(usize, &'static Quiet)> = OnceLock::new();
static STATE: AtomicU8 = AtomicU8::new(LOUD);
static FIELDS: OnceLock<Fields> = OnceLock::new();
static CHOSEN: Mutex<Vec<(u64, i32)>> = Mutex::new(Vec::new());
static NAMED: OnceLock<bool> = OnceLock::new();
static FOUND: Mutex<Vec<i32>> = Mutex::new(Vec::new());

pub(crate) fn install(build: &Build) {
    let Some(at) = TABLE.iter().find(|at| at.build == build.id) else {
        log::warn("offline: no mailbox addresses for this build; gifts show the game's own pictures and a gift whose picture is missing cannot be claimed");
        return;
    };

    let Some(base) = image::base() else {
        log::warn("offline: the game library's base could not be found; gifts show the game's own pictures and a gift whose picture is missing cannot be claimed");
        return;
    };

    if quiet(base, &at.claim) {
        log::info("offline: claiming a gift no longer opens the connecting dialog");
    } else {
        log::warn("offline: the mailbox's connecting dialog does not match this build; claiming a gift flashes it");
    }

    listing(base, at);

    if quiet(base, &at.pages) {
        log::info("offline: the mailbox no longer shows a page dot before its gifts are listed");
    } else {
        log::warn("offline: the mailbox's page count does not match this build; a page dot shows until its gifts are listed");
    }

    if FIELDS.set(Fields { code: at.code, failed: at.failed }).is_err() {
        log::warn("offline: the mailbox pictures were set up twice");
        return;
    }

    match image::hook(base, at.setup.offset, at.setup.head, at.setup.length, setup as Setup as usize) {
        Some(trampoline) => SETUP.store(trampoline, Ordering::Release),
        None => log::warn("offline: the mailbox's picture code does not match this build; gifts show the game's own pictures and a gift whose picture is missing cannot be claimed"),
    }
}

fn listing(base: usize, at: &'static Addresses) {
    if !image::holds(base, at.list.offset, at.list.expected) {
        log::warn("offline: the mailbox's list request does not match this build; opening a mailbox that holds gifts flashes the connecting dialog");
        return;
    }

    match image::hook(base, at.check.offset, at.check.head, at.check.length, check as Check as usize) {
        Some(trampoline) => {
            CHECK.store(trampoline, Ordering::Release);
            if LIST.set((base, &at.list)).is_err() {
                log::warn("offline: the mailbox's list request was located twice");
            }
            log::info("offline: opening a mailbox that holds gifts no longer opens the connecting dialog");
        }
        None if quiet(base, &at.list) => log::warn("offline: the mailbox's opening code does not match this build; the connecting dialog is off for an empty mailbox too, which shows the main menu for a moment"),
        None => log::warn("offline: the mailbox's opening code does not match this build; opening a mailbox that holds gifts flashes the connecting dialog"),
    }
}

fn hush(wanted: bool) {
    let Some(&(base, at)) = LIST.get() else {
        return;
    };

    let state = STATE.load(Ordering::Acquire);
    let target = if wanted { HUSHED } else { LOUD };
    if state == STUCK || state == target {
        return;
    }

    let (from, to) = if wanted { (at.expected, at.replacement) } else { (at.replacement, at.expected) };
    if image::holds(base, at.offset, from) && image::patch(base, at.offset, to) {
        STATE.store(target, Ordering::Release);
    } else {
        STATE.store(STUCK, Ordering::Release);
        log::error("offline: the mailbox's connecting dialog could not be switched; it stays as it is");
    }
}

unsafe extern "C" fn check(inbox: *mut c_void, name: *mut c_void) -> usize {
    let original = CHECK.load(Ordering::Acquire);
    if original == 0 {
        log::error("offline: the mailbox was opened before the patch was ready; it stays empty");
        return 1;
    }

    hush(gifts::count() > 0);
    unsafe { mem::transmute::<usize, Check>(original)(inbox, name) }
}

fn quiet(base: usize, at: &Quiet) -> bool {
    image::holds(base, at.offset, at.expected) && image::patch(base, at.offset, at.replacement)
}

pub(super) fn choose(pictures: Vec<(u64, i32)>) {
    *CHOSEN.lock().unwrap_or_else(PoisonError::into_inner) = pictures;
}

pub(super) fn usual() -> Option<i32> {
    (!named()).then_some(UNSET)
}

pub(super) fn picture(row: u32) -> Option<i32> {
    let table = table()?;
    let row = usize::try_from(row).ok().filter(|row| *row < ROWS)?;
    let cell = |row: usize, field: usize| unsafe { ((table + row * ROW + field) as *const i32).read() };

    let row = if cell(row, CATEGORY) == MEDAL { (0..ROWS).find(|other| cell(*other, CATEGORY) == MEDAL && cell(*other, INDEX) == cell(row, INDEX)).unwrap_or(row) } else { row };
    let number = if named() { cell(row, PICTURE) } else { UNSET };

    if number == UNSET { i32::try_from(row).ok() } else { Some(number) }
}

pub(super) fn exists(number: i32) -> bool {
    let mut found = FOUND.lock().unwrap_or_else(PoisonError::into_inner);
    if found.contains(&number) {
        return true;
    }

    let present = number >= 0 && LANGUAGES.iter().all(|language| packs::read(&format!("img045_{number:02}_{}.png", language.code())).is_some());
    if present {
        found.push(number);
    }
    present
}

fn named() -> bool {
    if let Some(named) = NAMED.get() {
        return *named;
    }

    let Some(bytes) = packs::read(ITEMS) else {
        return true;
    };
    let text = String::from_utf8_lossy(&bytes);
    let named = text.trim_start_matches('\u{feff}').lines().next().and_then(|header| header.split(',').nth(PICTURE_COLUMN)).is_some_and(|name| name.trim() == PICTURE_NAME);

    *NAMED.get_or_init(|| {
        if !named {
            log::warn("offline: Gatyaitembuy.csv is an older file without picture numbers, which would give every gift the Speed Up picture; gifts show their item rows' pictures instead");
        }
        named
    })
}

fn table() -> Option<usize> {
    screen::app().zip(screen::layout()).map(|(app, at)| app + at.items)
}

fn chosen(entry: *mut c_void, fields: &Fields) -> Option<i32> {
    let text = unsafe { &*entry.byte_add(fields.code).cast::<Text>() };
    let code = str::from_utf8(text.bytes()).ok().and_then(gifts::code)?;

    CHOSEN.lock().unwrap_or_else(PoisonError::into_inner).iter().find(|(listed, _)| *listed == code).map(|&(_, number)| number)
}

fn fill(table: usize, number: i32) -> [i32; ROWS] {
    let mut kept = [UNSET; ROWS];
    for (row, kept) in kept.iter_mut().enumerate() {
        let cell = (table + row * ROW + PICTURE) as *mut i32;
        *kept = unsafe { cell.read() };
        unsafe { cell.write(number) };
    }
    kept
}

fn restore(table: usize, kept: &[i32; ROWS]) {
    for (row, number) in kept.iter().enumerate() {
        unsafe { ((table + row * ROW + PICTURE) as *mut i32).write(*number) };
    }
}

unsafe extern "C" fn setup(entry: *mut c_void) {
    let original = SETUP.load(Ordering::Acquire);

    let Some(fields) = FIELDS.get().filter(|_| original != 0) else {
        log::error("offline: a mailbox gift was shown before the patch was ready; it has no picture or text");
        return;
    };

    let setup = unsafe { mem::transmute::<usize, Setup>(original) };

    match chosen(entry, fields).zip(table()) {
        Some((number, table)) => {
            let kept = fill(table, number);
            unsafe { setup(entry) };
            restore(table, &kept);
        }
        None => unsafe { setup(entry) },
    }

    let failed = unsafe { entry.byte_add(fields.failed).cast::<u8>() };
    if unsafe { failed.read() } != 0 {
        unsafe { failed.write(0) };
        log::warn("offline: a gift's picture is not in this game; it shows a question mark and can still be claimed");
    }
}
