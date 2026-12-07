use std::{
    mem, ptr,
    sync::atomic::{AtomicUsize, Ordering},
};

use proxy::{image, log};

use super::{Hook, chapter, health, rules};

const STEP: i32 = 50;
const BASE: i32 = 2;
const STAGE_SETUP: usize = 3;

type Writer = unsafe extern "C" fn(usize, usize) -> usize;

const WRAPPERS: [Writer; 4] = [wrapper::<0>, wrapper::<1>, wrapper::<2>, wrapper::<3>];

static WRITERS: [AtomicUsize; 4] = [const { AtomicUsize::new(0) }; 4];
static TIER: AtomicUsize = AtomicUsize::new(0);

pub(super) fn install(base: usize, tier: usize, hooks: &[Hook; 4]) -> bool {
    if !hooks.iter().all(|hook| image::holds(base, hook.offset, hook.head)) {
        log::warn("triptych: the code that sets deploy costs does not match this build; deploy costs stay vanilla");
        return false;
    }

    for ((hook, wrapper), slot) in hooks.iter().zip(WRAPPERS).zip(&WRITERS) {
        let Some(trampoline) = image::hook(base, hook.offset, hook.head, hook.length, wrapper as usize) else {
            log::error("triptych: a deploy cost hook could not be installed; deploy costs stay vanilla");
            return false;
        };

        slot.store(trampoline, Ordering::Release);
    }

    TIER.store(tier, Ordering::Release);
    true
}

unsafe extern "C" fn wrapper<const INDEX: usize>(first: usize, second: usize) -> usize {
    let original = WRITERS[INDEX].load(Ordering::Acquire);

    if original == 0 {
        log::error("triptych: a deploy cost setter ran before the patch was ready and was skipped");
        return 0;
    }

    let result = unsafe { mem::transmute::<usize, Writer>(original)(first, second) };
    settle();
    if INDEX == STAGE_SETUP {
        health::settle();
    }
    result
}

fn settle() {
    let rules = rules::current();
    let tier = TIER.load(Ordering::Acquire);

    if tier == 0 {
        return;
    }

    let Some(cost) = chapter().and_then(|index| rules?.get(index)?.cost) else {
        return;
    };

    unsafe { ptr::write_volatile(tier as *mut i32, cost / STEP - BASE) };
}
