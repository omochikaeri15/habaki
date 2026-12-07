use std::{mem, ptr, sync::OnceLock};

use proxy::{image, log};

use super::{Health, chapter, magnification, rules};

const ENEMY: i32 = 1;
const PERCENT: i32 = 100;

type Setter = unsafe extern "C" fn(i32, i32);

struct Base {
    stage: usize,
    latch: usize,
    set_max: Setter,
    set_now: Setter,
}

static BASE: OnceLock<Base> = OnceLock::new();

pub(super) fn install(base: usize, app: usize, latch: usize, health: &Health) -> bool {
    if !image::holds(base, health.set_max.offset, health.set_max.head) || !image::holds(base, health.set_now.offset, health.set_now.head) {
        log::warn("triptych: the enemy base's health setters do not match this build; eoc.tsv cannot change the enemy base's health");
        return false;
    }

    let found = Base {
        stage: app + health.stage,
        latch: app + latch,
        set_max: unsafe { mem::transmute::<usize, Setter>(base + health.set_max.offset) },
        set_now: unsafe { mem::transmute::<usize, Setter>(base + health.set_now.offset) },
    };

    BASE.set(found).is_ok()
}

pub(super) fn settle() {
    let Some(base) = BASE.get() else {
        return;
    };

    let Some(index) = chapter() else {
        return;
    };

    if unsafe { ptr::read_volatile(base.latch as *const u8) } != 0 {
        return;
    }

    let percent = if magnification::own() { Some(PERCENT) } else { rules::chapter(index).and_then(|rules| rules.base) };
    let Some(percent) = percent else {
        return;
    };

    let stage = unsafe { ptr::read_volatile(base.stage as *const i32) };
    let health = i32::try_from(i64::from(stage) * i64::from(percent) / i64::from(PERCENT)).unwrap_or(i32::MAX);

    unsafe {
        (base.set_max)(ENEMY, health);
        (base.set_now)(ENEMY, health);
    }
}
