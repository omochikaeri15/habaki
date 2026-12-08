pub(crate) mod inquiry;
pub(super) mod language;

use std::{
    ffi::{CStr, c_void},
    mem, ptr, slice,
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

use proxy::{Build, image, log, original, save};

const CODE: &[u8] = b"offline";
const WORD: usize = size_of::<usize>();
const END: usize = WORD;
const KEY: usize = 3 * WORD;
const LONGEST: usize = 1024;
const DELETE: &CStr = c"_ZdlPv";
const LOCK: &CStr = c"_ZNSt6__ndk15mutex4lockEv";
const UNLOCK: &CStr = c"_ZNSt6__ndk15mutex6unlockEv";

#[cfg(target_pointer_width = "64")]
const NEW: &CStr = c"_ZnwmRKSt9nothrow_t";
#[cfg(target_pointer_width = "32")]
const NEW: &CStr = c"_ZnwjRKSt9nothrow_t";

type Publish = unsafe extern "C" fn(usize);
type Lock = unsafe extern "C" fn(usize);
type New = unsafe extern "C" fn(usize, *const u8) -> *mut u8;
type Delete = unsafe extern "C" fn(*mut u8);

struct Check {
    offset: usize,
    head: &'static [u8],
}

struct Target {
    build: &'static str,
    mutex: usize,
    code: usize,
    flag: usize,
    token: usize,
    publish: Check,
    has: Check,
    getter: Check,
}

struct Game {
    mutex: usize,
    code: usize,
    flag: usize,
    token: usize,
    publish: Publish,
    lock: Lock,
    unlock: Lock,
    new: New,
    delete: Delete,
}

enum Found {
    Kept,
    Odd,
    Replaced([usize; 6]),
}

const TABLE: &[Target] = &[
    Target {
        build: "11b681f0f4ade956a112e09769917aed4d6c2b0e",
        mutex: 0x33_32b8,
        code: 0x3c_31f8,
        flag: 0x3c_3228,
        token: 0x3c_3260,
        publish: Check {
            offset: 0x6a_4ec0,
            head: &[
                0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x53, 0x48, 0x83, 0xec, 0x50, 0x49, 0x89, 0xfe, 0x64, 0x48, 0x8b, 0x04, 0x25, 0x28, 0x00, 0x00, 0x00, 0x48, 0x89, 0x45, 0xd8, 0x48,
                0x8d, 0x9f, 0xb8, 0x32, 0x33, 0x00, 0x48, 0x89, 0xdf, 0xe8, 0xc2, 0xf8, 0x54, 0x00, 0x49, 0x8b, 0x86, 0xf8, 0x31, 0x3c, 0x00, 0x49, 0x3b, 0x86, 0x00, 0x32, 0x3c, 0x00,
            ],
        },
        has: Check {
            offset: 0x6a_50b0,
            head: &[
                0x48, 0x8b, 0x8f, 0xf8, 0x31, 0x3c, 0x00, 0xb0, 0x01, 0x48, 0x3b, 0x8f, 0x00, 0x32, 0x3c, 0x00, 0x74, 0x01, 0xc3, 0x55, 0x48, 0x89, 0xe5, 0x53, 0x50, 0x48, 0x89, 0xfb, 0xe8, 0x9f, 0xfb, 0xff,
                0xff, 0x0f, 0xb6, 0x83, 0x28, 0x32, 0x3c, 0x00,
            ],
        },
        getter: Check { offset: 0x6a_5890, head: &[0x55, 0x48, 0x89, 0xe5, 0x53, 0x50, 0x48, 0x89, 0xfb, 0x48, 0x81, 0xc6, 0x60, 0x32, 0x3c, 0x00, 0xe8, 0x0b, 0xc7, 0x44, 0x00] },
    },
    Target {
        build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a",
        mutex: 0x33_32b8,
        code: 0x3c_31f8,
        flag: 0x3c_3228,
        token: 0x3c_3260,
        publish: Check {
            offset: 0x65_bd44,
            head: &[
                0xff, 0x43, 0x02, 0xd1, 0xfd, 0x7b, 0x05, 0xa9, 0xf7, 0x33, 0x00, 0xf9, 0xf6, 0x57, 0x07, 0xa9, 0xf4, 0x4f, 0x08, 0xa9, 0xfd, 0x43, 0x01, 0x91, 0x55, 0xd0, 0x3b, 0xd5, 0x16, 0x57, 0x86, 0x52,
                0xf3, 0x03, 0x00, 0xaa, 0xa8, 0x16, 0x40, 0xf9, 0x76, 0x06, 0xa0, 0x72, 0x17, 0x0c, 0x4f, 0x91, 0x00, 0x00, 0x16, 0x8b, 0xa8, 0x83, 0x1f, 0xf8, 0xa5, 0x27, 0x13, 0x94, 0xe8, 0xa6, 0x5f, 0xa9,
            ],
        },
        has: Check {
            offset: 0x65_bf64,
            head: &[
                0xfd, 0x7b, 0xbe, 0xa9, 0xf3, 0x0b, 0x00, 0xf9, 0xfd, 0x03, 0x00, 0x91, 0x13, 0x0c, 0x4f, 0x91, 0x68, 0xa6, 0x5f, 0xa9, 0x1f, 0x01, 0x09, 0xeb, 0x60, 0x00, 0x00, 0x54, 0x20, 0x00, 0x80, 0x52,
                0x03, 0x00, 0x00, 0x14, 0xe8, 0xfe, 0xff, 0x97, 0x60, 0xa2, 0x48, 0x39,
            ],
        },
        getter: Check { offset: 0x65_c758, head: &[0x09, 0x0c, 0x4f, 0x91, 0x20, 0x81, 0x09, 0x91, 0xb4, 0x2a, 0x0f, 0x14] },
    },
    Target {
        build: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e",
        mutex: 0x2c_645c,
        code: 0x35_41f4,
        flag: 0x35_420c,
        token: 0x35_4228,
        publish: Check {
            offset: 0x55_9f74,
            head: &[
                0xf0, 0x48, 0x2d, 0xe9, 0x10, 0xb0, 0x8d, 0xe2, 0x28, 0xd0, 0x4d, 0xe2, 0x00, 0x50, 0xa0, 0xe1, 0x38, 0x02, 0x9f, 0xe5, 0x00, 0x00, 0x8f, 0xe0, 0x00, 0x00, 0x90, 0xe5, 0x00, 0x00, 0x90, 0xe5,
                0x14, 0x00, 0x0b, 0xe5, 0x5c, 0x04, 0x06, 0xe3, 0x2c, 0x00, 0x40, 0xe3, 0x00, 0x40, 0x85, 0xe0, 0x04, 0x00, 0xa0, 0xe1, 0x44, 0xaa, 0x13, 0xeb, 0xf4, 0x01, 0x04, 0xe3, 0x35, 0x00, 0x40, 0xe3,
                0x00, 0x00, 0xb5, 0xe7, 0x04, 0x10, 0x95, 0xe5,
            ],
        },
        has: Check {
            offset: 0x55_a1e0,
            head: &[
                0x10, 0x4c, 0x2d, 0xe9, 0x08, 0xb0, 0x8d, 0xe2, 0xf4, 0x11, 0x04, 0xe3, 0x00, 0x40, 0xa0, 0xe1, 0x35, 0x10, 0x40, 0xe3, 0x01, 0x20, 0xb4, 0xe7, 0x01, 0x10, 0xa0, 0xe3, 0x04, 0x30, 0x94, 0xe5,
                0x03, 0x00, 0x52, 0xe1, 0x01, 0x00, 0x00, 0x0a, 0x01, 0x00, 0xa0, 0xe1, 0x10, 0x8c, 0xbd, 0xe8, 0xb5, 0xfe, 0xff, 0xeb, 0x18, 0x10, 0xd4, 0xe5,
            ],
        },
        getter: Check { offset: 0x55_aab8, head: &[0x00, 0x48, 0x2d, 0xe9, 0x0d, 0xb0, 0xa0, 0xe1, 0x8a, 0x1f, 0x81, 0xe2, 0xd5, 0x19, 0x81, 0xe2, 0xa9, 0xd9, 0x10, 0xeb, 0x00, 0x88, 0xbd, 0xe8] },
    },
    Target {
        build: "5dceb1d1188b0bede090e70987aa823161a08844",
        mutex: 0x2c_63f0,
        code: 0x35_417c,
        flag: 0x35_4194,
        token: 0x35_41b0,
        publish: Check {
            offset: 0x66_eaa0,
            head: &[
                0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x83, 0xec, 0x3c, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x5b, 0x81, 0xc3, 0x7a, 0x7b, 0x5e, 0x00, 0x8b, 0x7d, 0x08, 0x65, 0xa1, 0x14, 0x00, 0x00, 0x00, 0x89, 0x45,
                0xf0, 0x8d, 0xb7, 0xf0, 0x63, 0x2c, 0x00, 0x89, 0x34, 0x24, 0xe8, 0x71, 0x4b, 0x5c, 0x00, 0x8b, 0x87, 0x7c, 0x41, 0x35, 0x00, 0x3b, 0x87, 0x80, 0x41, 0x35, 0x00,
            ],
        },
        has: Check {
            offset: 0x66_ecd0,
            head: &[
                0x55, 0x89, 0xe5, 0x53, 0x56, 0x83, 0xec, 0x10, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x5b, 0x81, 0xc3, 0x4b, 0x79, 0x5e, 0x00, 0x8b, 0x75, 0x08, 0x8b, 0x8e, 0x7c, 0x41, 0x35, 0x00, 0xb0, 0x01, 0x3b,
                0x8e, 0x80, 0x41, 0x35, 0x00, 0x75, 0x0f, 0x89, 0x34, 0x24, 0xe8, 0x11, 0xfb, 0xff, 0xff, 0x0f, 0xb6, 0x86, 0x94, 0x41, 0x35, 0x00,
            ],
        },
        getter: Check {
            offset: 0x66_f540,
            head: &[
                0x55, 0x89, 0xe5, 0x53, 0x56, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x5b, 0x81, 0xc3, 0xde, 0x70, 0x5e, 0x00, 0x8b, 0x75, 0x08, 0xb8, 0xb0, 0x41, 0x35, 0x00, 0x03, 0x45, 0x0c, 0x83, 0xec, 0x08, 0x50,
                0x56, 0xe8, 0x2a, 0xe8, 0x4a, 0x00,
            ],
        },
    },
];

static GAME: OnceLock<Game> = OnceLock::new();
static UNSAVED: AtomicBool = AtomicBool::new(false);
static NOTHROW: u8 = 0;

pub(super) fn install(build: &Build) {
    let Some(target) = TABLE.iter().find(|target| target.build == build.id) else {
        log::warn("offline: no inquiry code addresses for this build; a loaded save keeps its own code");
        return;
    };

    let Some(base) = image::base() else {
        log::warn("offline: the game library's base could not be found; a loaded save keeps its own code");
        return;
    };

    if ![&target.publish, &target.has, &target.getter].iter().all(|check| image::holds(base, check.offset, check.head)) {
        log::warn("offline: the game's account code does not match this build; a loaded save keeps its own code");
        return;
    }

    let Some(game) = resolve(target, base) else {
        log::warn("offline: the game's allocator or mutex could not be found; a loaded save keeps its own code");
        return;
    };

    if GAME.set(game).is_err() {
        log::warn("offline: the account code was set up twice");
        return;
    }

    if !save::after_load(loaded) {
        log::warn("offline: a loaded save's inquiry code cannot be watched; it keeps its own code");
    }
}

pub(super) fn settle() {
    if UNSAVED.swap(false, Ordering::AcqRel) && !(save::now() && save::now()) {
        UNSAVED.store(true, Ordering::Release);
    }
}

fn resolve(target: &Target, base: usize) -> Option<Game> {
    let symbol = |name: &CStr| original(name).map(|symbol| symbol.as_ptr());

    Some(Game {
        mutex: target.mutex,
        code: target.code,
        flag: target.flag,
        token: target.token,
        publish: unsafe { mem::transmute::<usize, Publish>(base + target.publish.offset) },
        lock: unsafe { mem::transmute::<*mut c_void, Lock>(symbol(LOCK)?) },
        unlock: unsafe { mem::transmute::<*mut c_void, Lock>(symbol(UNLOCK)?) },
        new: unsafe { mem::transmute::<*mut c_void, New>(symbol(NEW)?) },
        delete: unsafe { mem::transmute::<*mut c_void, Delete>(symbol(DELETE)?) },
    })
}

fn loaded(app: usize) {
    let Some(game) = GAME.get() else {
        return;
    };

    let mutex = app + game.mutex;
    unsafe { (game.lock)(mutex) };
    let found = replace(game, app);
    unsafe { (game.unlock)(mutex) };

    match found {
        Found::Kept => {}
        Found::Odd => log::warn("offline: a loaded save's inquiry code does not look like a code; it is left as it is"),
        Found::Replaced(old) => {
            wipe(old[0], old[1]);
            wipe(old[3], old[4]);
            release(game, old[0]);
            release(game, old[3]);
            unsafe { (game.publish)(app) };
            UNSAVED.store(true, Ordering::Release);
            log::info("offline: a loaded save's inquiry code is replaced with offline and its password refresh token is cleared");
        }
    }
}

fn replace(game: &Game, app: usize) -> Found {
    let masked = app + game.code;
    let old = words(masked);

    let Some(code) = decode(&old) else {
        return Found::Odd;
    };
    if code == CODE {
        return Found::Kept;
    }

    let data = unsafe { (game.new)(CODE.len(), &raw const NOTHROW) };
    let key = unsafe { (game.new)(CODE.len(), &raw const NOTHROW) };
    if data.is_null() || key.is_null() {
        release(game, data as usize);
        release(game, key as usize);
        log::error("offline: no memory for the inquiry code; a loaded save keeps its own code");
        return Found::Kept;
    }

    unsafe {
        ptr::copy_nonoverlapping(CODE.as_ptr(), data, CODE.len());
        ptr::write_bytes(key, 0, CODE.len());
    }

    let (data, key) = (data as usize, key as usize);
    let fresh = [data, data + CODE.len(), data + CODE.len(), key, key + CODE.len(), key + CODE.len()];
    unsafe {
        (masked as *mut [usize; 6]).write(fresh);
        ((app + game.flag) as *mut u8).write(1);
    }

    clear(app + game.token);
    Found::Replaced(old)
}

fn words(masked: usize) -> [usize; 6] {
    unsafe { (masked as *const [usize; 6]).read() }
}

fn decode(masked: &[usize; 6]) -> Option<Vec<u8>> {
    let [begin, end, _, key, key_end, _] = *masked;
    let length = end.checked_sub(begin).filter(|&length| length <= LONGEST)?;
    if key_end.checked_sub(key) != Some(length) {
        return None;
    }
    if length == 0 {
        return Some(Vec::new());
    }

    let (data, key) = unsafe { (slice::from_raw_parts(begin as *const u8, length), slice::from_raw_parts(key as *const u8, length)) };
    Some(data.iter().zip(key.iter().rev()).map(|(byte, mask)| byte ^ mask).collect())
}

fn clear(masked: usize) {
    let [begin, end, _, key, key_end, _] = words(masked);
    if end.checked_sub(begin).is_none_or(|length| length > LONGEST) || key_end.checked_sub(key).is_none_or(|length| length > LONGEST) {
        log::warn("offline: the password refresh token does not look like one; it is left as it is");
        return;
    }

    wipe(begin, end);
    wipe(key, key_end);
    unsafe {
        ((masked + END) as *mut usize).write(begin);
        ((masked + KEY + END) as *mut usize).write(key);
    }
}

fn wipe(begin: usize, end: usize) {
    if begin != 0 && end > begin {
        unsafe { ptr::write_bytes(begin as *mut u8, 0, end - begin) };
    }
}

fn release(game: &Game, buffer: usize) {
    if buffer != 0 {
        unsafe { (game.delete)(buffer as *mut u8) };
    }
}
