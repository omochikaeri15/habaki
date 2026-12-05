use std::{
    ffi::c_void,
    mem,
    sync::{
        OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
};

use proxy::{Build, Language, image, log};

use super::LANGUAGES;

const WORD: usize = size_of::<usize>();
const INDEX: usize = WORD;
const LIST: usize = 2 * WORD;
const VALUE: usize = size_of::<i32>();
const OFFERED: [(Language, i32); 6] = [(Language::En, 3), (Language::Fr, 5), (Language::It, 6), (Language::De, 7), (Language::Es, 8), (Language::Th, 9)];

struct Hook {
    offset: usize,
    head: &'static [u8],
    length: usize,
}

struct Site {
    offset: usize,
    head: &'static [u8],
}

struct Addresses {
    build: &'static str,
    language: usize,
    list: usize,
    load: Hook,
    button: Hook,
    set: Site,
    store: Site,
    settings: Site,
    quiet: &'static [u8],
}

const TABLE: &[Addresses] = &[
    Addresses {
        build: "11b681f0f4ade956a112e09769917aed4d6c2b0e",
        language: 0xfd_88d0,
        list: 0xc3_cbc0,
        load: Hook {
            offset: 0x68_b120,
            head: &[0x55, 0x48, 0x89, 0xe5, 0x41, 0x56, 0x53, 0x48, 0x83, 0xec, 0x30, 0x64, 0x48, 0x8b, 0x04, 0x25, 0x28, 0x00, 0x00, 0x00],
            length: 20,
        },
        button: Hook {
            offset: 0x68_bfd0,
            head: &[0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x53, 0x48, 0x81, 0xec, 0xf8, 0x00, 0x00, 0x00],
            length: 20,
        },
        set: Site {
            offset: 0x68_b240,
            head: &[
                0x55, 0x48, 0x89, 0xe5, 0x41, 0x56, 0x53, 0x48, 0x83, 0xec, 0x60, 0x89, 0xf3, 0x64, 0x48, 0x8b, 0x04, 0x25, 0x28, 0x00, 0x00, 0x00, 0x48, 0x89, 0x45, 0xe8, 0xe8, 0x51, 0xd8, 0x14, 0x00, 0x89, 0x98, 0x90,
                0x75, 0x39, 0x00,
            ],
        },
        store: Site { offset: 0x68_b3b0, head: &[0x55, 0x48, 0x89, 0xe5, 0x41, 0x56, 0x53, 0x48, 0x83, 0xec, 0x70, 0x89, 0xf3, 0x64, 0x48, 0x8b] },
        settings: Site { offset: 0x8d_3ca0, head: &[0x55, 0x48, 0x89, 0xe5, 0x41, 0x56, 0x53, 0x48, 0x8b, 0x1e] },
        quiet: &[0xc3],
    },
    Addresses {
        build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a",
        language: 0xf0_9ee0,
        list: 0xb6_e17c,
        load: Hook { offset: 0x64_4b70, head: &[0xff, 0x83, 0x01, 0xd1, 0xfd, 0x7b, 0x03, 0xa9, 0xf5, 0x23, 0x00, 0xf9, 0xf4, 0x4f, 0x05, 0xa9], length: 16 },
        button: Hook { offset: 0x64_5b28, head: &[0xff, 0x03, 0x05, 0xd1, 0xfd, 0x7b, 0x10, 0xa9, 0xfc, 0x5f, 0x11, 0xa9, 0xf6, 0x57, 0x12, 0xa9], length: 16 },
        set: Site {
            offset: 0x64_4cc0,
            head: &[
                0xff, 0x43, 0x02, 0xd1, 0xfd, 0x7b, 0x06, 0xa9, 0xf5, 0x3b, 0x00, 0xf9, 0xf4, 0x4f, 0x08, 0xa9, 0xfd, 0x83, 0x01, 0x91, 0x55, 0xd0, 0x3b, 0xd5, 0xf3, 0x03, 0x01, 0x2a, 0xa8, 0x16, 0x40, 0xf9, 0xa8, 0x83,
                0x1f, 0xf8, 0x37, 0x82, 0x04, 0x94, 0x14, 0xb2, 0x8e, 0x52, 0x34, 0x07, 0xa0, 0x72, 0x13, 0x68, 0x34, 0xb8,
            ],
        },
        store: Site { offset: 0x64_4e4c, head: &[0xff, 0xc3, 0x02, 0xd1, 0xfd, 0x7b, 0x08, 0xa9, 0xf5, 0x4b, 0x00, 0xf9, 0xf4, 0x4f, 0x0a, 0xa9] },
        settings: Site { offset: 0x84_6d2c, head: &[0xfd, 0x7b, 0xbe, 0xa9, 0xf4, 0x4f, 0x01, 0xa9, 0xfd, 0x03, 0x00, 0x91] },
        quiet: &[0xc0, 0x03, 0x5f, 0xd6],
    },
    Addresses {
        build: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e",
        language: 0xd9_7728,
        list: 0xa6_ac80,
        load: Hook { offset: 0x53_f04c, head: &[0x30, 0x48, 0x2d, 0xe9, 0x08, 0xb0, 0x8d, 0xe2], length: 8 },
        button: Hook { offset: 0x54_034c, head: &[0xf0, 0x4b, 0x2d, 0xe9, 0x18, 0xb0, 0x8d, 0xe2], length: 8 },
        set: Site {
            offset: 0x53_f1e0,
            head: &[
                0x30, 0x48, 0x2d, 0xe9, 0x08, 0xb0, 0x8d, 0xe2, 0x30, 0xd0, 0x4d, 0xe2, 0xa4, 0x01, 0x9f, 0xe5, 0x48, 0x59, 0x09, 0xe3, 0x01, 0x40, 0xa0, 0xe1, 0x32, 0x50, 0x40, 0xe3, 0x00, 0x00, 0x8f, 0xe0, 0x00, 0x00,
                0x90, 0xe5, 0x00, 0x00, 0x90, 0xe5, 0x0c, 0x00, 0x0b, 0xe5, 0x57, 0xfd, 0x04, 0xeb, 0x05, 0x40, 0x80, 0xe7,
            ],
        },
        store: Site { offset: 0x53_f3a4, head: &[0x30, 0x48, 0x2d, 0xe9, 0x08, 0xb0, 0x8d, 0xe2, 0x48, 0xd0, 0x4d, 0xe2, 0xac, 0x04, 0x9f, 0xe5] },
        settings: Site { offset: 0x77_d4f8, head: &[0x30, 0x48, 0x2d, 0xe9, 0x08, 0xb0, 0x8d, 0xe2] },
        quiet: &[0x1e, 0xff, 0x2f, 0xe1],
    },
    Addresses {
        build: "5dceb1d1188b0bede090e70987aa823161a08844",
        language: 0xf8_6354,
        list: 0xc5_9978,
        load: Hook { offset: 0x65_2ea0, head: &[0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x83, 0xec, 0x2c], length: 9 },
        button: Hook { offset: 0x65_3f50, head: &[0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x81, 0xec, 0xbc, 0x00, 0x00, 0x00], length: 12 },
        set: Site {
            offset: 0x65_2fe0,
            head: &[
                0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x83, 0xec, 0x4c, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x5b, 0x81, 0xc3, 0x3a, 0x36, 0x60, 0x00, 0x8b, 0x75, 0x0c, 0x65, 0xa1, 0x14, 0x00, 0x00, 0x00, 0x89, 0x45, 0xf0, 0xe8,
                0x5a, 0x63, 0x16, 0x00, 0x89, 0xb0, 0xd4, 0x98, 0x32, 0x00,
            ],
        },
        store: Site { offset: 0x65_3180, head: &[0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x83, 0xec, 0x5c, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x5b, 0x81] },
        settings: Site { offset: 0x8c_ca60, head: &[0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x83, 0xec, 0x0c] },
        quiet: &[0xc3],
    },
];

type Load = unsafe extern "C" fn(*mut c_void) -> u32;
type Set = unsafe extern "C" fn(*mut c_void, i32);
type Button = unsafe extern "C" fn(*const c_void, *mut c_void, *mut c_void);

struct Game {
    language: usize,
    list: usize,
    set: Set,
    store: Set,
    only: Option<i32>,
}

static GAME: OnceLock<Game> = OnceLock::new();
static LOAD: AtomicUsize = AtomicUsize::new(0);
static BUTTON: AtomicUsize = AtomicUsize::new(0);

pub(crate) fn install(build: &Build) {
    let offered: Vec<i32> = OFFERED.iter().filter(|(language, _)| LANGUAGES.contains(language)).map(|&(_, value)| value).collect();

    if offered.len() == OFFERED.len() {
        return;
    }

    if offered.is_empty() {
        log::warn("offline: none of the patch's languages is one this game offers; the language list stays as the game has it");
        return;
    }

    let Some(at) = TABLE.iter().find(|at| at.build == build.id) else {
        log::warn("offline: no language addresses for this build; every language stays selectable");
        return;
    };

    let Some(base) = image::base() else {
        log::warn("offline: the game library's base could not be found; every language stays selectable");
        return;
    };

    let listed = OFFERED.iter().enumerate().all(|(i, &(_, value))| image::holds(base, at.list + i * VALUE, &value.to_le_bytes()));
    if !listed || !image::holds(base, at.set.offset, at.set.head) || !image::holds(base, at.store.offset, at.store.head) {
        log::warn("offline: the game's language code does not match; every language stays selectable");
        return;
    }

    let only = match offered.as_slice() {
        [only] => Some(*only),
        _ => None,
    };

    let game = Game {
        language: base + at.language,
        list: base + at.list,
        set: unsafe { mem::transmute::<usize, Set>(base + at.set.offset) },
        store: unsafe { mem::transmute::<usize, Set>(base + at.store.offset) },
        only,
    };

    if GAME.set(game).is_err() {
        log::warn("offline: the language rules were set up twice");
        return;
    }

    match image::hook(base, at.load.offset, at.load.head, at.load.length, load as Load as usize) {
        Some(trampoline) => LOAD.store(trampoline, Ordering::Release),
        None => log::warn("offline: the saved language could not be hooked; the game starts in the language it saved"),
    }

    match image::hook(base, at.button.offset, at.button.head, at.button.length, button as Button as usize) {
        Some(trampoline) => BUTTON.store(trampoline, Ordering::Release),
        None => log::warn("offline: the language buttons could not be hooked; every language in the list can be picked"),
    }

    if only.is_some() && !(image::holds(base, at.settings.offset, at.settings.head) && image::patch(base, at.settings.offset, at.quiet)) {
        log::warn("offline: the Change Language button could not be turned off; it opens the language list");
    }

    let names: Vec<String> = offered.iter().map(|&value| name(value)).collect();
    log::info(&format!("offline: languages offered: {}", names.join(" ")));
}

fn allowed(value: i32) -> bool {
    OFFERED.iter().any(|(language, offered)| *offered == value && LANGUAGES.contains(language))
}

fn name(value: i32) -> String {
    OFFERED.iter().find(|&&(_, offered)| offered == value).map_or_else(|| value.to_string(), |(language, _)| language.code().to_string())
}

impl Game {
    fn current(&self) -> i32 {
        unsafe { (self.language as *const i32).read() }
    }

    fn settled(&self, window: *mut c_void, stored: bool) -> bool {
        let current = self.current();

        match self.only {
            Some(only) => {
                if !stored || current != only {
                    unsafe {
                        (self.set)(window, only);
                        (self.store)(window, 0);
                    }
                    log::info(&format!("offline: the language is set to {}, the only one offered", name(only)));
                }
                true
            }
            None if stored && !allowed(current) => {
                log::info(&format!("offline: the saved language {} is not offered; the language list is shown again", name(current)));
                false
            }
            None => stored,
        }
    }

    fn picked(&self, func: *const c_void) -> Option<i32> {
        if func.is_null() {
            return None;
        }

        let list = unsafe { func.byte_add(LIST).cast::<usize>().read() };
        let index = usize::try_from(unsafe { func.byte_add(INDEX).cast::<i32>().read() }).ok()?;

        (list == self.list && index < OFFERED.len()).then(|| unsafe { ((list + index * VALUE) as *const i32).read() })
    }
}

unsafe extern "C" fn load(window: *mut c_void) -> u32 {
    let original = LOAD.load(Ordering::Acquire);

    let Some(game) = GAME.get().filter(|_| original != 0) else {
        log::error("offline: the saved language was asked for before the patch was ready; the language list is shown");
        return 0;
    };

    let stored = unsafe { mem::transmute::<usize, Load>(original)(window) } & 0xff != 0;
    u32::from(game.settled(window, stored))
}

unsafe extern "C" fn button(func: *const c_void, pressed: *mut c_void, state: *mut c_void) {
    let original = BUTTON.load(Ordering::Acquire);

    if original == 0 {
        log::error("offline: a language button was pressed before the patch was ready; it does nothing");
        return;
    }

    if GAME.get().and_then(|game| game.picked(func)).is_some_and(|value| !allowed(value)) {
        return;
    }

    unsafe { mem::transmute::<usize, Button>(original)(func, pressed, state) };
}
