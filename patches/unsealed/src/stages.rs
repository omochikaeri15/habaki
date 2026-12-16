use std::{
    ffi::c_void,
    mem,
    sync::atomic::{AtomicI32, AtomicUsize, Ordering},
};

use proxy::{Build, image, log};

type Parse = unsafe extern "C" fn(*mut i32, *mut c_void) -> i32;
type Read = unsafe extern "C" fn(*mut c_void) -> u8;

struct Site {
    build: &'static str,
    parse: usize,
    head: &'static [u8],
    read: usize,
    enemies: i32,
}

const TABLE: &[Site] = &[
    Site {
        build: "11b681f0f4ade956a112e09769917aed4d6c2b0e",
        parse: 0x9d_af00,
        head: &[0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x53, 0x50, 0x49, 0x89, 0xf6, 0x48, 0x89, 0xfb],
        read: 0x38_4620,
        enemies: 802,
    },
    Site {
        build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a",
        parse: 0x92_fde4,
        head: &[0xfd, 0x7b, 0xbd, 0xa9, 0xf5, 0x0b, 0x00, 0xf9, 0xf4, 0x4f, 0x02, 0xa9, 0xfd, 0x03, 0x00, 0x91],
        read: 0x38_0b10,
        enemies: 802,
    },
    Site {
        build: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e",
        parse: 0x88_07d0,
        head: &[0x70, 0x4c, 0x2d, 0xe9, 0x10, 0xb0, 0x8d, 0xe2],
        read: 0x24_2ff4,
        enemies: 802,
    },
    Site {
        build: "5dceb1d1188b0bede090e70987aa823161a08844",
        parse: 0x9e_ef10,
        head: &[0x55, 0x89, 0xe5, 0x53, 0x57, 0x56],
        read: 0x31_3260,
        enemies: 802,
    },
];

static PARSE: AtomicUsize = AtomicUsize::new(0);
static READ: AtomicUsize = AtomicUsize::new(0);
static ENEMIES: AtomicI32 = AtomicI32::new(0);

pub(crate) fn install(build: &Build) -> bool {
    let Some(site) = TABLE.iter().find(|site| site.build == build.id) else {
        log::error("unsealed: no stage loader address for this build");
        return false;
    };

    let Some(base) = image::base() else {
        log::error("unsealed: the game library's base could not be found");
        return false;
    };

    READ.store(base + site.read, Ordering::Release);
    ENEMIES.store(site.enemies, Ordering::Release);

    let Some(trampoline) = image::hook(base, site.parse, site.head, site.head.len(), parse as Parse as usize) else {
        log::error("unsealed: the stage loader's enemy rows do not match this build's code");
        return false;
    };

    PARSE.store(trampoline, Ordering::Release);
    true
}

unsafe extern "C" fn parse(entry: *mut i32, reader: *mut c_void) -> i32 {
    let (original, read) = (PARSE.load(Ordering::Acquire), READ.load(Ordering::Acquire));

    if original == 0 || read == 0 {
        log::error("unsealed: a stage was read before the patch was ready; its enemy list ends here");
        unsafe { entry.write(0) };
        return 0;
    }

    let (original, read) = unsafe { (mem::transmute::<usize, Parse>(original), mem::transmute::<usize, Read>(read)) };
    let enemies = ENEMIES.load(Ordering::Acquire);
    let mut last = unsafe { original(entry, reader) };

    loop {
        let row = unsafe { entry.read() };

        if row == 0 || (2..enemies + 2).contains(&row) {
            return last;
        }

        log::warn(&format!("unsealed: a stage lists enemy {}, which this version of the game does not have; that row is left out", i64::from(row) - 2));

        if unsafe { read(reader) } == 0 {
            unsafe { entry.write(0) };
            return last;
        }

        last = unsafe { original(entry, reader) };
    }
}
