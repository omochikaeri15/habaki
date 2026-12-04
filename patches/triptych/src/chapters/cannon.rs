use std::{
    mem,
    sync::atomic::{AtomicUsize, Ordering},
};

use proxy::{image, log};

use super::{CHAPTERS, Hook, chapter, rules};

const FRAMES: i32 = 30;
const VANILLA: [i32; CHAPTERS] = [0, 450, 900];
const FLOOR: i32 = 950;

type Charge = unsafe extern "C" fn() -> i32;

static CHARGE: AtomicUsize = AtomicUsize::new(0);

pub(super) fn install(base: usize, hook: &Hook) -> bool {
    let Some(trampoline) = image::hook(base, hook.offset, hook.head, hook.length, charge as Charge as usize) else {
        log::warn("triptych: the cannon recharge code does not match this build; cannon recharge stays vanilla");
        return false;
    };

    CHARGE.store(trampoline, Ordering::Release);
    true
}

unsafe extern "C" fn charge() -> i32 {
    let original = CHARGE.load(Ordering::Acquire);

    if original == 0 {
        log::error("triptych: the cannon recharge was asked for before the patch was ready; the shortest one is used");
        return FLOOR;
    }

    let frames = unsafe { mem::transmute::<usize, Charge>(original)() };
    adjusted(frames)
}

fn adjusted(frames: i32) -> i32 {
    let Some(index) = chapter() else {
        return frames;
    };

    let (Some(seconds), Some(vanilla)) = (rules::chapter(index).and_then(|chapter| chapter.cannon), VANILLA.get(index)) else {
        return frames;
    };

    frames.saturating_add(seconds * FRAMES - vanilla).max(FLOOR)
}
