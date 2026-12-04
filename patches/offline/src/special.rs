use std::{
    fs,
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicU32, Ordering},
    },
};

use proxy::log;

use super::{
    calendar,
    jni::{Env, Object},
    random::Stream,
    screen,
};

const USED: u8 = 1;
const FRESH: u8 = 0;
const WEEK: i64 = 7;
const ODDS: usize = 10;
const LENGTH: i64 = 3;
const GRACE: u32 = 600;
const FILE: &str = "offline-special";

static PATH: OnceLock<String> = OnceLock::new();
static SPENT: Mutex<Option<i64>> = Mutex::new(None);
static FRAMES: AtomicU32 = AtomicU32::new(0);
static OPENED: Mutex<Option<i64>> = Mutex::new(None);

pub(crate) fn attach(env: Env, activity: Object) {
    if PATH.get().is_some() || !env.push_frame(4) {
        return;
    }

    let folder = env.files_dir(activity);
    env.pop_frame();

    let Some(folder) = folder else {
        log::warn("offline: the app's files folder could not be read; a used starter special is not remembered");
        return;
    };

    let path = format!("{folder}/{FILE}");
    if let Some(week) = fs::read_to_string(&path).ok().and_then(|text| text.trim().parse().ok())
        && let Ok(mut spent) = SPENT.lock()
    {
        *spent = Some(week);
    }
    if PATH.set(path).is_err() {
        log::warn("offline: the starter special state was attached twice");
    }
}

pub(crate) fn settle() {
    let Some((app, special)) = screen::app().zip(screen::layout().map(|at| at.special)) else {
        return;
    };

    let frame = FRAMES.fetch_add(1, Ordering::AcqRel);
    let now = calendar::now();
    let week = now.day.div_euclid(WEEK);
    let offered = Stream::new(&format!("starter-special-{week}")).below(ODDS) == 0 && now.day.rem_euclid(WEEK) < LENGTH;
    let spent = SPENT.lock().ok().and_then(|spent| *spent) == Some(week);

    if !offered || spent || frame < GRACE {
        write(app, special, USED);
        return;
    }

    let Ok(mut opened) = OPENED.lock() else {
        return;
    };
    if *opened != Some(week) {
        *opened = Some(week);
        write(app, special, FRESH);
        log::info(&format!("offline: starter special offered this week ({week})"));
        return;
    }

    if read(app, special) == USED || read(app, special + 1) == USED {
        remember(week);
        write(app, special, USED);
    }
}

fn remember(week: i64) {
    if let Ok(mut spent) = SPENT.lock() {
        *spent = Some(week);
    }
    log::info("offline: the starter special was used; it is off until the next offer");
    match PATH.get() {
        Some(path) => {
            if let Err(err) = fs::write(path, week.to_string()) {
                log::warn(&format!("offline: the used starter special could not be saved: {err}"));
            }
        }
        None => log::warn("offline: the used starter special is not saved: no files folder"),
    }
}

fn read(app: usize, offset: usize) -> u8 {
    unsafe { ((app + offset) as *const u8).read() }
}

fn write(app: usize, special: usize, value: u8) {
    unsafe {
        ((app + special) as *mut u8).write(value);
        ((app + special + 1) as *mut u8).write(value);
    }
}
