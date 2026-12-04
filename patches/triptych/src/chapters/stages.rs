use std::{
    ffi::c_void,
    mem,
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
};

use proxy::{cxx::Text, image, log};

use super::{CHAPTERS, Hook, chapter, magnification, rules};

const STAGE: &[u8] = b"stage";
const CSV: &[u8] = b".csv";
const MAP: &[u8] = b"stageNormal0.csv";
const LAST: u32 = 47;
const MOONS: [u32; 2] = [49, 50];

type Open = unsafe extern "C" fn(*mut c_void, *const Text, u8, u8) -> u8;

struct Request {
    index: usize,
    local: String,
    stage: bool,
}

static OPEN: AtomicUsize = AtomicUsize::new(0);
static NOTED: [AtomicBool; CHAPTERS] = [const { AtomicBool::new(false) }; CHAPTERS];

pub(super) fn install(base: usize, hook: &Hook) -> bool {
    let Some(trampoline) = image::hook(base, hook.offset, hook.head, hook.length, open as Open as usize) else {
        log::warn("triptych: the game's file opener does not match this build; every chapter keeps the shared stage files");
        return false;
    };

    OPEN.store(trampoline, Ordering::Release);
    true
}

unsafe extern "C" fn open(stream: *mut c_void, name: *const Text, plain: u8, memory: u8) -> u8 {
    let original = OPEN.load(Ordering::Acquire);

    if original == 0 {
        log::error("triptych: a file was opened before the patch was ready and could not be read");
        return 0;
    }

    let original = unsafe { mem::transmute::<usize, Open>(original) };

    let request = unsafe { name.as_ref() }.and_then(|name| own(name.bytes()));

    if request.as_ref().is_some_and(|request| request.stage) {
        magnification::loaded(false);
    }

    if let Some(request) = request.filter(|_| plain == 0 && memory == 0) {
        rules::current();

        let visible = request.local.strip_suffix('\0').unwrap_or(&request.local);
        let text = Text::long(visible.as_bytes());
        let opened = unsafe { original(stream, &raw const text, plain, memory) };

        if opened != 0 {
            if request.stage {
                magnification::loaded(true);
            }

            note(request.index, visible);
            return opened;
        }
    }

    unsafe { original(stream, name, plain, memory) }
}

fn own(name: &[u8]) -> Option<Request> {
    let stage = stage(name);

    if stage.is_none() && name != MAP {
        return None;
    }

    let index = chapter()?;
    let local = stage.map_or_else(|| format!("stageNormal0_{index}.csv\0"), |stage| format!("stage{index:02}_{stage:02}.csv\0"));

    Some(Request { index, local, stage: stage.is_some() })
}

fn stage(name: &[u8]) -> Option<u32> {
    let [tens @ b'0'..=b'9', ones @ b'0'..=b'9'] = *name.strip_prefix(STAGE)?.strip_suffix(CSV)? else {
        return None;
    };

    let number = u32::from(tens - b'0') * 10 + u32::from(ones - b'0');
    (number <= LAST).then_some(number).or_else(|| MOONS.contains(&number).then_some(LAST))
}

fn note(index: usize, local: &str) {
    if !NOTED[index].swap(true, Ordering::AcqRel) {
        log::info(&format!("triptych: chapter {} plays its own stage files, starting with {local}", index + 1));
    }
}
