use std::{
    arch::naked_asm,
    mem, ptr,
    sync::{
        OnceLock,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
};

use proxy::{Build, image, log};

use super::{CHAPTERS, Hook};

const FLAGS: [(usize, u32); 5] = [(0, 1), (0xc, 2), (0x14, 1), (0x24, 1), (0x34, 1)];
const STAGES: usize = 48;
const CELL: usize = size_of::<u32>();
const CLEAR_ROW: usize = 0xd0;
const CLEAR_KEY: usize = 0xcc;
const TREASURE_ROW: usize = 0xc8;
const TREASURE_KEY: usize = 0xc4;
const CLEARED: u32 = 48;
const MOON: u32 = 47;
const ONCE: u32 = 1;
const SUPERIOR: u32 = 3;

struct Save {
    tutorial: usize,
    selected: usize,
    progress: usize,
    key: usize,
    clears: usize,
    treasures: usize,
}

struct Layout {
    build: &'static str,
    reset: Hook,
    call: usize,
    call_bytes: &'static [u8],
    save: Save,
}

const LAYOUTS: &[Layout] = &[
    Layout {
        build: "11b681f0f4ade956a112e09769917aed4d6c2b0e",
        reset: Hook {
            offset: 0x7d_50e0,
            head: &[0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x53, 0x48, 0x83, 0xec, 0x78, 0x49, 0x89, 0xfd, 0x64, 0x48, 0x8b, 0x04],
            length: 17,
        },
        call: 0x4c_6432,
        call_bytes: &[0xe8, 0xa9, 0xec, 0x30, 0x00],
        save: Save { tutorial: 0xc170, selected: 0xc7bc, progress: 0xc7e4, key: 0xc80c, clears: 0xc810, treasures: 0xd030 },
    },
    Layout {
        build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a",
        reset: Hook { offset: 0x76_2754, head: &[0xff, 0x83, 0x05, 0xd1, 0xfd, 0x7b, 0x10, 0xa9, 0xfc, 0x6f, 0x11, 0xa9, 0xfa, 0x67, 0x12, 0xa9], length: 16 },
        call: 0x4a_f6e4,
        call_bytes: &[0x1c, 0xcc, 0x0a, 0x94],
        save: Save { tutorial: 0xc170, selected: 0xc7bc, progress: 0xc7e4, key: 0xc80c, clears: 0xc810, treasures: 0xd030 },
    },
    Layout {
        build: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e",
        reset: Hook { offset: 0x67_b4bc, head: &[0xf0, 0x4f, 0x2d, 0xe9, 0x1c, 0xb0, 0x8d, 0xe2, 0x04, 0xd0, 0x4d, 0xe2, 0x04, 0x8b, 0x2d, 0xed], length: 8 },
        call: 0x38_48d4,
        call_bytes: &[0xf8, 0xda, 0x0b, 0xeb],
        save: Save { tutorial: 0x6b70, selected: 0x70d8, progress: 0x7100, key: 0x7128, clears: 0x712c, treasures: 0x794c },
    },
    Layout {
        build: "5dceb1d1188b0bede090e70987aa823161a08844",
        reset: Hook { offset: 0x7b_5730, head: &[0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x83, 0xec, 0x6c, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x5b, 0x81], length: 6 },
        call: 0x46_9500,
        call_bytes: &[0xe8, 0x2b, 0xc2, 0x34, 0x00],
        save: Save { tutorial: 0x6b04, selected: 0x706c, progress: 0x7094, key: 0x70bc, clears: 0x70c0, treasures: 0x78e0 },
    },
];

type Entry = unsafe extern "C" fn();
type Reset = unsafe extern "C" fn(usize);

static SAVE: OnceLock<&'static Save> = OnceLock::new();
static RESET: AtomicUsize = AtomicUsize::new(0);
static BOOT: AtomicUsize = AtomicUsize::new(0);
static DONE: AtomicBool = AtomicBool::new(false);

pub(super) fn install(build: &Build, base: usize) -> bool {
    let Some(at) = LAYOUTS.iter().find(|at| at.build == build.id) else {
        log::warn("triptych: no test start addresses for this build; a new save starts as usual");
        return false;
    };

    if !image::holds(base, at.call, at.call_bytes) {
        log::warn("triptych: the save loading code does not match this build; a new save starts as usual");
        return false;
    }

    if SAVE.set(&at.save).is_err() {
        return false;
    }

    BOOT.store(base + at.call + at.call_bytes.len(), Ordering::Release);

    let Some(trampoline) = image::hook(base, at.reset.offset, at.reset.head, at.reset.length, entry as Entry as usize) else {
        log::warn("triptych: the save reset does not match this build; a new save starts as usual");
        return false;
    };

    RESET.store(trampoline, Ordering::Release);
    true
}

#[cfg(target_arch = "x86_64")]
#[unsafe(naked)]
unsafe extern "C" fn entry() {
    naked_asm!("mov rsi, qword ptr [rsp]", "jmp {reset}", reset = sym reset)
}

#[cfg(target_arch = "aarch64")]
#[unsafe(naked)]
unsafe extern "C" fn entry() {
    naked_asm!("mov x1, x30", "b {reset}", reset = sym reset)
}

#[cfg(target_arch = "arm")]
#[unsafe(naked)]
unsafe extern "C" fn entry() {
    naked_asm!("mov r1, lr", "b {reset}", reset = sym reset)
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn entry() {
    naked_asm!(
        "mov eax, dword ptr [esp]",
        "mov ecx, dword ptr [esp + 4]",
        "sub esp, 4",
        "push eax",
        "push ecx",
        "call {reset}",
        "add esp, 12",
        "ret",
        reset = sym reset,
    )
}

unsafe extern "C" fn reset(app: usize, from: usize) {
    let original = RESET.load(Ordering::Acquire);

    if original == 0 {
        log::error("triptych: the save was reset before the patch was ready, and the reset was skipped");
        return;
    }

    unsafe { mem::transmute::<usize, Reset>(original)(app) };

    if from != BOOT.load(Ordering::Acquire) || DONE.swap(true, Ordering::AcqRel) {
        return;
    }

    if let Some(save) = SAVE.get() {
        clear(app, save);
    }
}

fn clear(app: usize, save: &Save) {
    for (offset, value) in FLAGS {
        put(app + save.tutorial + offset, value);
    }

    let key = get(app + save.key);

    for chapter in 0..CHAPTERS {
        put(app + save.selected + chapter * CELL, MOON);
        put(app + save.progress + chapter * CELL, key ^ CLEARED);

        let clears = app + save.clears + chapter * CLEAR_ROW;
        let treasures = app + save.treasures + chapter * TREASURE_ROW;
        let (clear_key, treasure_key) = (get(clears + CLEAR_KEY), get(treasures + TREASURE_KEY));

        for stage in 0..STAGES {
            put(clears + stage * CELL, clear_key ^ ONCE);
            put(treasures + stage * CELL, treasure_key ^ SUPERIOR);
        }
    }

    log::info("triptych: test start: the blank save has chapters 1 to 3 cleared with superior treasures; a saved game loads over it");
}

fn get(at: usize) -> u32 {
    unsafe { ptr::read_unaligned(at as *const u32) }
}

fn put(at: usize, value: u32) {
    unsafe { ptr::write_unaligned(at as *mut u32, value) };
}
