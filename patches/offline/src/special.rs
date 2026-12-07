use std::sync::{
    Mutex, OnceLock,
    atomic::{AtomicU32, Ordering},
};

use proxy::{log, save::Entry};

use super::{
    calendar::{self, Now},
    overrides::{self, Content},
    random::Stream,
    screen, seed,
};

const USED: u8 = 1;
const FRESH: u8 = 0;
const WEEK: i64 = 7;
const ODDS: usize = 10;
const LENGTH: i64 = 3;
const GRACE: u32 = 600;

static SPENT: Entry = Entry::new("offline.special");
static FRAMES: AtomicU32 = AtomicU32::new(0);
static OPENED: Mutex<Option<i64>> = Mutex::new(None);
static PLANNED: OnceLock<Vec<overrides::Entry>> = OnceLock::new();

pub(crate) fn settle() {
    let Some((app, special)) = screen::app().zip(screen::layout().map(|at| at.special)) else {
        return;
    };

    if FRAMES.fetch_add(1, Ordering::AcqRel) < GRACE {
        write(app, special, USED);
        return;
    }

    let Some(offer) = offer().filter(|offer| SPENT.read(day) != Some(*offer)) else {
        write(app, special, USED);
        return;
    };

    let Ok(mut opened) = OPENED.lock() else {
        return;
    };
    if *opened != Some(offer) {
        *opened = Some(offer);
        write(app, special, FRESH);
        log::info(&format!("offline: starter special offered (the offer from day {offer})"));
        return;
    }

    if read(app, special) == USED || read(app, special + 1) == USED {
        SPENT.write(&offer.to_le_bytes());
        log::info("offline: the starter special was used; it is off until the next offer");
        write(app, special, USED);
    }
}

fn offer() -> Option<i64> {
    let now = calendar::now();

    if let Some(planned) = planned() {
        let day = calendar::game_day(now);
        let listed = planned.iter().filter(|entry| matches!(entry.content, Content::Special { .. })).filter_map(|entry| identity(entry, now, day)).min();
        let default = planned.iter().any(|entry| matches!(entry.content, Content::Default) && entry.when.run(day).is_some());
        if listed.is_some() || !default {
            return listed;
        }
    }

    let week = now.day.div_euclid(WEEK);
    let seed = seed::existing()?;
    (now.day.rem_euclid(WEEK) < LENGTH && Stream::seeded(&format!("starter-special-{week}"), seed).below(ODDS) == 0).then_some(week * WEEK)
}

fn identity(entry: &overrides::Entry, now: Now, day: i64) -> Option<i64> {
    if entry.hours.is_empty() { entry.when.run(day).map(|(start, _)| start) } else { entry.occurrences(now).into_iter().map(|(start, _)| start).min() }
}

fn planned() -> Option<&'static [overrides::Entry]> {
    if let Some(planned) = PLANNED.get() {
        return Some(planned.as_slice());
    }

    let planned = overrides::bonuses()?.into_iter().filter(|entry| matches!(entry.content, Content::Special { .. } | Content::Default)).collect();
    Some(PLANNED.get_or_init(|| planned).as_slice())
}

fn day(bytes: &[u8]) -> Option<i64> {
    bytes.try_into().ok().map(i64::from_le_bytes)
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
