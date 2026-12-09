use std::{
    fs, mem, slice,
    sync::{
        Mutex, MutexGuard, OnceLock, PoisonError,
        atomic::{AtomicI32, AtomicUsize, Ordering},
    },
};

use libc::{gettid, pid_t};

use super::{
    Build,
    block::{self, Entries, Read},
    dispatch::Slots,
    image, log,
};

const WORD: usize = size_of::<usize>();
const WRITE: usize = 5 * WORD;
const BYTES: usize = 2 * WORD;
const SIZE: usize = 3 * WORD;
const LARGEST: usize = 64 << 20;

struct Hook {
    offset: usize,
    head: &'static [u8],
    length: usize,
}

struct Addresses {
    build: &'static str,
    section: Hook,
    parse: Hook,
    reset: Hook,
    restart: Hook,
    save: (usize, [u8; 16]),
    memory: (usize, usize),
    data: usize,
}

const TABLE: &[Addresses] = &[
    Addresses {
        build: "11b681f0f4ade956a112e09769917aed4d6c2b0e",
        section: Hook {
            offset: 0x99_ab40,
            head: &[0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x53, 0x48, 0x81, 0xec, 0x98, 0x00, 0x00, 0x00, 0x48, 0x89, 0xf3, 0x49],
            length: 20,
        },
        parse: Hook {
            offset: 0xac_8a30,
            head: &[0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x53, 0x48, 0x81, 0xec, 0x78, 0x01, 0x00, 0x00, 0x48, 0x89, 0xf3, 0x48],
            length: 20,
        },
        reset: Hook {
            offset: 0x7d_50e0,
            head: &[0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x53, 0x48, 0x83, 0xec, 0x78, 0x49, 0x89, 0xfd, 0x64, 0x48, 0x8b, 0x04],
            length: 17,
        },
        restart: Hook {
            offset: 0xa1_2f70,
            head: &[0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x53, 0x48, 0x81, 0xec, 0xc8, 0x00, 0x00, 0x00, 0x48, 0x89, 0xfb, 0x64],
            length: 20,
        },
        save: (0xad_c040, [0x55, 0x48, 0x89, 0xe5, 0x53, 0x48, 0x83, 0xec, 0x28, 0x64, 0x48, 0x8b, 0x04, 0x25, 0x28, 0x00]),
        memory: (0xc0_1b98, 0x38_1b90),
        data: 0x28,
    },
    Addresses {
        build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a",
        section: Hook { offset: 0x8f_7594, head: &[0xff, 0x43, 0x05, 0xd1, 0xe9, 0x23, 0x0e, 0x6d, 0xfd, 0x7b, 0x0f, 0xa9, 0xfc, 0x6f, 0x10, 0xa9, 0xfa, 0x67, 0x11, 0xa9], length: 16 },
        parse: Hook { offset: 0xa0_4358, head: &[0xe8, 0x0f, 0x19, 0xfc, 0xfd, 0x7b, 0x01, 0xa9, 0xfc, 0x6f, 0x02, 0xa9, 0xfa, 0x67, 0x03, 0xa9, 0xf8, 0x5f, 0x04, 0xa9], length: 16 },
        reset: Hook { offset: 0x76_2754, head: &[0xff, 0x83, 0x05, 0xd1, 0xfd, 0x7b, 0x10, 0xa9, 0xfc, 0x6f, 0x11, 0xa9, 0xfa, 0x67, 0x12, 0xa9, 0xf8, 0x5f, 0x13, 0xa9], length: 16 },
        restart: Hook { offset: 0x96_0dc8, head: &[0xff, 0xc3, 0x04, 0xd1, 0xfd, 0x7b, 0x0d, 0xa9, 0xfc, 0x6f, 0x0e, 0xa9, 0xfa, 0x67, 0x0f, 0xa9, 0xf8, 0x5f, 0x10, 0xa9], length: 16 },
        save: (0xa1_4814, [0xff, 0x03, 0x01, 0xd1, 0xfd, 0x7b, 0x02, 0xa9, 0xf4, 0x4f, 0x03, 0xa9, 0xfd, 0x83, 0x00, 0x91]),
        memory: (0xb3_2ff8, 0x37_e168),
        data: 0x28,
    },
    Addresses {
        build: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e",
        section: Hook { offset: 0x84_2524, head: &[0xf0, 0x4f, 0x2d, 0xe9, 0x1c, 0xb0, 0x8d, 0xe2, 0x04, 0xd0, 0x4d, 0xe2, 0x04, 0x8b, 0x2d, 0xed], length: 8 },
        parse: Hook { offset: 0x96_bc00, head: &[0xf0, 0x4f, 0x2d, 0xe9, 0x1c, 0xb0, 0x8d, 0xe2, 0x55, 0xdf, 0x4d, 0xe2, 0x01, 0x60, 0xa0, 0xe1], length: 8 },
        reset: Hook { offset: 0x67_b4bc, head: &[0xf0, 0x4f, 0x2d, 0xe9, 0x1c, 0xb0, 0x8d, 0xe2, 0x04, 0xd0, 0x4d, 0xe2, 0x04, 0x8b, 0x2d, 0xed], length: 8 },
        restart: Hook { offset: 0x8b_9764, head: &[0xf0, 0x4f, 0x2d, 0xe9, 0x1c, 0xb0, 0x8d, 0xe2, 0xa4, 0xd0, 0x4d, 0xe2, 0x00, 0x90, 0xa0, 0xe1], length: 8 },
        save: (0x97_d520, [0x10, 0x4c, 0x2d, 0xe9, 0x08, 0xb0, 0x8d, 0xe2, 0x10, 0xd0, 0x4d, 0xe2, 0x94, 0x20, 0x9f, 0xe5]),
        memory: (0xa4_d9d4, 0x24_02bc),
        data: 0x18,
    },
    Addresses {
        build: "5dceb1d1188b0bede090e70987aa823161a08844",
        section: Hook { offset: 0x9a_9be0, head: &[0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x81, 0xec, 0x8c, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00], length: 6 },
        parse: Hook { offset: 0xaf_4f40, head: &[0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x81, 0xec, 0x1c, 0x01, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00], length: 6 },
        reset: Hook { offset: 0x7b_5730, head: &[0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x83, 0xec, 0x6c, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x5b, 0x81], length: 6 },
        restart: Hook { offset: 0xa2_c590, head: &[0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x81, 0xec, 0xac, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00], length: 6 },
        save: (0xb0_7750, [0x55, 0x89, 0xe5, 0x53, 0x56, 0x83, 0xec, 0x20, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x5b, 0x81, 0xc3]),
        memory: (0xc3_c6b4, 0x31_0490),
        data: 0x18,
    },
];

pub type Loaded = fn(usize);
pub type Restarting = fn(usize, Moment);

#[derive(Clone, Copy)]
pub enum Moment {
    BeforeReset,
    AfterReset,
}

type Section = unsafe extern "C" fn(usize, usize) -> usize;
type Parse = unsafe extern "C" fn(usize, usize) -> usize;
type Reset = unsafe extern "C" fn(usize) -> usize;
type Restart = unsafe extern "C" fn(usize) -> usize;
type Save = unsafe extern "C" fn(usize) -> usize;
type Write = unsafe extern "C" fn(usize, *const u8, i32) -> usize;
type Bytes = unsafe extern "C" fn(usize) -> *const u8;
type Size = unsafe extern "C" fn(usize) -> usize;

struct Game {
    save: Save,
    memory: usize,
    data: usize,
}

struct Store {
    entries: Entries,
    pending: bool,
    app: Option<usize>,
    loader: Option<pid_t>,
}

static INSTALLED: OnceLock<bool> = OnceLock::new();
static GAME: OnceLock<Game> = OnceLock::new();
static SECTION: AtomicUsize = AtomicUsize::new(0);
static PARSE: AtomicUsize = AtomicUsize::new(0);
static RESET: AtomicUsize = AtomicUsize::new(0);
static RESTART: AtomicUsize = AtomicUsize::new(0);
static RESTARTING: AtomicI32 = AtomicI32::new(0);
static STORE: Mutex<Store> = Mutex::new(Store { entries: Entries::new(), pending: false, app: None, loader: None });
static LOADED: Slots = Slots::new();
static RESTARTED: Slots = Slots::new();

pub struct Entry {
    key: &'static str,
}

impl Entry {
    pub const fn new(key: &'static str) -> Self {
        assert!(block::valid(key.as_bytes()), "an entry key is 1 to 64 bytes of a-z, 0-9, '.', '_' and '-'");
        Self { key }
    }

    pub fn read<T>(&self, decode: impl FnOnce(&[u8]) -> Option<T>) -> Option<T> {
        store().entries.get(self.key).map(Vec::as_slice).and_then(decode)
    }

    pub fn write(&self, value: &[u8]) {
        let mut store = store();

        if store.entries.get(self.key).is_some_and(|old| old == value) {
            return;
        }

        store.entries.insert(self.key.to_owned(), value.to_vec());
        store.pending = true;
    }

    pub fn remove(&self) {
        let mut store = store();

        if store.entries.remove(self.key).is_some() {
            store.pending = true;
        }
    }

    pub fn read_or_write<T>(&self, decode: impl FnOnce(&[u8]) -> Option<T>, make: impl FnOnce() -> (T, Vec<u8>)) -> T {
        let mut store = store();

        if let Some(value) = store.entries.get(self.key).map(Vec::as_slice).and_then(decode) {
            return value;
        }

        let (value, bytes) = make();
        store.entries.insert(self.key.to_owned(), bytes);
        store.pending = true;
        value
    }
}

pub fn install(build: &Build) -> bool {
    *INSTALLED.get_or_init(|| setup(build))
}

pub fn after_load(handler: Loaded) -> bool {
    LOADED.add(handler as usize, "save load handler")
}

pub fn around_restart(handler: Restarting) -> bool {
    RESTARTED.add(handler as usize, "Restart Pack handler")
}

pub fn restart_hooked() -> bool {
    RESTART.load(Ordering::Acquire) != 0
}

pub fn flush() {
    commit(false);
}

pub fn now() -> bool {
    commit(true)
}

fn commit(always: bool) -> bool {
    let Some(game) = GAME.get() else {
        return false;
    };

    let app = {
        let mut store = store();

        if let Some(loader) = store.loader {
            if loader != unsafe { gettid() } && fs::metadata(format!("/proc/self/task/{loader}")).is_ok() {
                return false;
            }
            store.loader = None;
        }

        if !always && !store.pending {
            return false;
        }
        let Some(app) = store.app else {
            return false;
        };

        store.pending = false;
        app
    };

    log::info(if always { "the game is saved now" } else { "patch data changed, so the game is saved now" });
    unsafe { (game.save)(app) };
    true
}

fn setup(build: &Build) -> bool {
    let Some(at) = TABLE.iter().find(|at| at.build == build.id) else {
        log::error("no save addresses for this build; patch data cannot be kept in the save");
        return false;
    };

    let Some(base) = image::base() else {
        log::error("the game library's base could not be found; patch data cannot be kept in the save");
        return false;
    };

    let word = |offset: usize| unsafe { ((base + offset) as *const usize).read() };
    let hooks = [(&at.section, section as Section as usize, &SECTION), (&at.parse, parse as Parse as usize, &PARSE), (&at.reset, reset as Reset as usize, &RESET)];

    let heads = [("its last section", at.section.offset, at.section.head), ("its parse", at.parse.offset, at.parse.head), ("its reset", at.reset.offset, at.reset.head), ("its write", at.save.0, &at.save.1[..])];
    if let Some((part, offset, head)) = heads.iter().find(|(_, offset, head)| !image::holds(base, *offset, head)) {
        log::error(&format!("the game's save code does not match this build at {part} (found {}); patch data cannot be kept in the save", image::found(base, *offset, head.len())));
        return false;
    }

    if word(at.memory.0 + WORD) != base + at.memory.1 {
        log::error("the game's memory stream does not match this build; patch data cannot be kept in the save");
        return false;
    }

    let game = Game { save: unsafe { mem::transmute::<usize, Save>(base + at.save.0) }, memory: base + at.memory.0, data: at.data };
    if GAME.set(game).is_err() {
        log::error("the save layer was set up twice");
        return false;
    }

    for (hook, target, original) in hooks {
        let Some(trampoline) = image::hook(base, hook.offset, hook.head, hook.length, target) else {
            log::error("a save hook could not be installed; patch data cannot be kept in the save");
            return false;
        };
        original.store(trampoline, Ordering::Release);
    }

    keep_on_restart(base, &at.restart);
    log::info("patch data is kept in the save");
    true
}

fn keep_on_restart(base: usize, hook: &Hook) {
    if !image::holds(base, hook.offset, hook.head) {
        log::error("the game's Restart Pack code does not match this build; using the pack clears patch data");
        return;
    }

    match image::hook(base, hook.offset, hook.head, hook.length, restart as Restart as usize) {
        Some(trampoline) => RESTART.store(trampoline, Ordering::Release),
        None => log::error("the Restart Pack hook could not be installed; using the pack clears patch data"),
    }
}

fn store() -> MutexGuard<'static, Store> {
    STORE.lock().unwrap_or_else(PoisonError::into_inner)
}

unsafe extern "C" fn section(app: usize, stream: usize) -> usize {
    let original = SECTION.load(Ordering::Acquire);
    if original == 0 {
        log::error("the game wrote a save before the save layer was ready; that save is incomplete");
        return 0;
    }

    let result = unsafe { mem::transmute::<usize, Section>(original)(app, stream) };
    append(app, stream);
    result
}

fn append(app: usize, stream: usize) {
    let block = {
        let mut store = store();
        store.app = Some(app);
        block::encode(&store.entries)
    };

    if block.is_empty() {
        return;
    }

    let Ok(len) = i32::try_from(block.len()) else {
        log::error("the patch data is too large for the save; it is not written");
        return;
    };

    let write = unsafe { mem::transmute::<usize, Write>(method(stream, WRITE)) };
    unsafe { write(stream, block.as_ptr(), len) };
}

unsafe extern "C" fn parse(app: usize, stream: usize) -> usize {
    let original = PARSE.load(Ordering::Acquire);
    if original == 0 {
        log::error("the game read a save before the save layer was ready; the save was not read");
        return 0;
    }

    let found = GAME.get().and_then(|game| contents(game, stream));
    let result = unsafe { mem::transmute::<usize, Parse>(original)(app, stream) };

    if result & 0xff == 0 {
        log::warn("the game could not read a save; patch data stays as it was");
        return result;
    }

    let entries = match found {
        Some(Read::Entries(entries)) => {
            log::info(&format!("the save carries {} patch entries", entries.len()));
            entries
        }
        Some(Read::Absent) => {
            log::info("the save carries no patch data");
            Entries::new()
        }
        Some(Read::Unknown(format)) => {
            log::warn(&format!("the save's patch data is in format {format}, which this build cannot read; it is dropped"));
            Entries::new()
        }
        Some(Read::Broken) => {
            log::warn("the save's patch data is damaged; it is dropped");
            Entries::new()
        }
        None => {
            log::warn("the save came from a stream whose bytes cannot be seen; its patch data starts empty");
            Entries::new()
        }
    };

    {
        let mut store = store();
        store.entries = entries;
        store.pending = false;
        store.app = Some(app);
        store.loader = Some(unsafe { gettid() });
    }

    for handler in LOADED.each() {
        let handler = unsafe { mem::transmute::<usize, Loaded>(handler) };
        handler(app);
    }
    result
}

fn contents(game: &Game, stream: usize) -> Option<Read> {
    if unsafe { (stream as *const usize).read() } != game.memory {
        return None;
    }

    let data = unsafe { ((stream + game.data) as *const usize).read() };
    if data == 0 {
        return None;
    }

    let bytes = unsafe { mem::transmute::<usize, Bytes>(method(data, BYTES))(data) };
    let size = unsafe { mem::transmute::<usize, Size>(method(data, SIZE))(data) };

    (!bytes.is_null() && size <= LARGEST).then(|| block::decode(unsafe { slice::from_raw_parts(bytes, size) }))
}

fn method(object: usize, slot: usize) -> usize {
    unsafe { (((object as *const usize).read() + slot) as *const usize).read() }
}

unsafe extern "C" fn restart(app: usize) -> usize {
    let original = RESTART.load(Ordering::Acquire);
    if original == 0 {
        log::error("the game applied its Restart Pack before the save layer was ready; the pack was skipped");
        return 0;
    }

    RESTARTING.store(unsafe { gettid() }, Ordering::Release);
    let result = unsafe { mem::transmute::<usize, Restart>(original)(app) };
    RESTARTING.store(0, Ordering::Release);
    result
}

unsafe extern "C" fn reset(app: usize) -> usize {
    let original = RESET.load(Ordering::Acquire);
    if original == 0 {
        log::error("the game reset its save before the save layer was ready; the reset was skipped");
        return 0;
    }

    let restarting = RESTARTING.load(Ordering::Acquire) == unsafe { gettid() };
    if restarting {
        log::info("the Restart Pack resets the game's save on the same account; patch data is kept");
        around(app, Moment::BeforeReset);
    } else {
        let mut store = store();
        store.entries.clear();
        store.pending = false;
        store.loader = Some(unsafe { gettid() });
    }

    let result = unsafe { mem::transmute::<usize, Reset>(original)(app) };
    if restarting {
        around(app, Moment::AfterReset);
    }
    result
}

fn around(app: usize, moment: Moment) {
    for handler in RESTARTED.each() {
        let handler = unsafe { mem::transmute::<usize, Restarting>(handler) };
        handler(app, moment);
    }
}
