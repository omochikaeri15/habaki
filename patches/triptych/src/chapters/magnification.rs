use std::{
    mem, ptr,
    sync::{
        OnceLock,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
};

use proxy::{image, log};

use super::Layout;

const ENTRY: usize = 0x38;
const MAGNIFICATION: usize = 0x24;

type Health = unsafe extern "C" fn(usize, usize, usize, usize, usize) -> usize;
type Attack = unsafe extern "C" fn(usize, usize, usize, usize, usize, usize, usize, usize) -> usize;
type Shield = unsafe extern "C" fn(usize, usize, usize, usize) -> usize;

struct Places {
    latch: usize,
    flag: usize,
    entries: usize,
}

static PLACES: OnceLock<Places> = OnceLock::new();
static ORIGINALS: [AtomicUsize; 3] = [const { AtomicUsize::new(0) }; 3];
static ACTIVE: AtomicBool = AtomicBool::new(false);
static OWN: AtomicBool = AtomicBool::new(false);

pub(super) fn install(base: usize, at: &Layout) -> bool {
    let matching = at.stats.iter().all(|stat| image::holds(base, stat.hook.offset, stat.hook.head) && image::holds(base, stat.site, stat.read));

    if !matching {
        log::warn("triptych: the enemy strength code does not match this build; per-chapter stage files keep the chapter's strength");
        return false;
    }

    let app = base + at.app;

    if PLACES.set(Places { latch: app + at.latch, flag: app + at.flag, entries: app + at.entries }).is_err() {
        return false;
    }

    let targets = [health as Health as usize, attack as Attack as usize, shield as Shield as usize];

    for ((stat, target), slot) in at.stats.iter().zip(targets).zip(&ORIGINALS) {
        let Some(trampoline) = image::hook(base, stat.hook.offset, stat.hook.head, stat.hook.length, target) else {
            log::error("triptych: an enemy strength hook could not be installed; per-chapter stage files keep the chapter's strength");
            return false;
        };

        slot.store(trampoline, Ordering::Release);
    }

    if !at.stats.iter().all(|stat| image::patch(base, stat.site, stat.redirect)) {
        log::error("triptych: the enemy strength code could not be redirected; per-chapter stage files keep the chapter's strength");
        return false;
    }

    ACTIVE.store(true, Ordering::Release);
    true
}

pub(super) fn loaded(own: bool) {
    OWN.store(own, Ordering::Release);
}

pub(super) fn own() -> bool {
    OWN.load(Ordering::Acquire)
}

unsafe extern "C" fn health(first: usize, second: usize, third: usize, fourth: usize, entry: usize) -> usize {
    let Some(original) = original(0) else {
        return 0;
    };

    prepare(entry);
    unsafe { mem::transmute::<usize, Health>(original)(first, second, third, fourth, entry) }
}

unsafe extern "C" fn attack(first: usize, second: usize, third: usize, fourth: usize, entry: usize, sixth: usize, seventh: usize, eighth: usize) -> usize {
    let Some(original) = original(1) else {
        return 0;
    };

    prepare(entry);
    unsafe { mem::transmute::<usize, Attack>(original)(first, second, third, fourth, entry, sixth, seventh, eighth) }
}

unsafe extern "C" fn shield(first: usize, second: usize, third: usize, entry: usize) -> usize {
    let Some(original) = original(2) else {
        return 0;
    };

    prepare(entry);
    unsafe { mem::transmute::<usize, Shield>(original)(first, second, third, entry) }
}

fn original(index: usize) -> Option<usize> {
    let address = ORIGINALS[index].load(Ordering::Acquire);

    if address == 0 {
        log::error("triptych: an enemy's strength was asked for before the patch was ready; it was skipped");
        return None;
    }

    Some(address)
}

fn prepare(entry: usize) {
    let Some(places) = PLACES.get() else {
        return;
    };

    let latch = unsafe { ptr::read_volatile(places.latch as *const u8) };
    let own = ACTIVE.load(Ordering::Acquire) && OWN.load(Ordering::Acquire) && magnified(places, entry);

    unsafe { ptr::write_volatile(places.flag as *mut u8, latch | u8::from(own)) };
}

fn magnified(places: &Places, entry: usize) -> bool {
    let Ok(index) = usize::try_from(entry as u32 as i32) else {
        return false;
    };

    let begin = unsafe { ptr::read_volatile(places.entries as *const usize) };
    let end = unsafe { ptr::read_volatile((places.entries + size_of::<usize>()) as *const usize) };
    let count = end.checked_sub(begin).filter(|_| begin != 0).map_or(0, |bytes| bytes / ENTRY);

    index < count && unsafe { ptr::read_unaligned((begin + index * ENTRY + MAGNIFICATION) as *const i32) } != 0
}
