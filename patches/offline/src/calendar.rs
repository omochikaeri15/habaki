use std::{mem, ptr};

use libc::{localtime_r, mktime, time, time_t, tm};

pub(crate) const EPOCH: i64 = days_from_civil(2026, 1, 1);
pub(crate) const SWITCH: u32 = 1100;

#[derive(Clone, Copy)]
pub(crate) struct Now {
    pub(crate) day: i64,
    pub(crate) hhmm: u32,
}

pub(crate) fn now() -> Now {
    clock().1
}

pub(crate) fn clock() -> (i64, Now) {
    let seconds: time_t = unsafe { time(ptr::null_mut()) };
    let now = local(seconds).map_or(Now { day: (seconds as i64).div_euclid(86_400), hhmm: 0 }, |local| Now {
        day: days_from_civil(i64::from(local.tm_year) + 1900, (local.tm_mon + 1) as u32, local.tm_mday as u32),
        hhmm: (local.tm_hour * 100 + local.tm_min) as u32,
    });

    (seconds as i64, now)
}

pub(crate) fn last_switch() -> i64 {
    let seconds: time_t = unsafe { time(ptr::null_mut()) };
    let midnight = (seconds as i64).div_euclid(86_400) * 86_400;

    local(seconds).map_or(midnight, |mut local| {
        let switch = if (local.tm_hour * 100 + local.tm_min) as u32 >= SWITCH { SWITCH } else { 0 };
        local.tm_hour = (switch / 100) as i32;
        local.tm_min = (switch % 100) as i32;
        local.tm_sec = 0;
        local.tm_isdst = -1;
        let at: time_t = unsafe { mktime(&raw mut local) };
        if at == -1 { midnight } else { at as i64 }
    })
}

fn local(seconds: time_t) -> Option<tm> {
    let mut local: tm = unsafe { mem::zeroed() };

    (!unsafe { localtime_r(&raw const seconds, &raw mut local) }.is_null()).then_some(local)
}

pub(crate) const fn game_day(now: Now) -> i64 {
    if now.hhmm < SWITCH { now.day - 1 } else { now.day }
}

pub(crate) const fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year - era * 400;
    let shifted = (month as i64 + 9) % 12;
    let of_year = (153 * shifted + 2) / 5 + day as i64 - 1;
    let of_era_day = of_era * 365 + of_era / 4 - of_era / 100 + of_year;

    era * 146_097 + of_era_day - 719_468
}

pub(crate) const fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let of_era = days - era * 146_097;
    let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted = (5 * of_year + 2) / 153;
    let day = (of_year - (153 * shifted + 2) / 5 + 1) as u32;
    let month = if shifted < 10 { shifted + 3 } else { shifted - 9 } as u32;
    let year = year_of_era + era * 400 + if month <= 2 { 1 } else { 0 };

    (year, month, day)
}

pub(crate) const fn stamp(days: i64) -> u32 {
    let (year, month, day) = civil_from_days(days);
    year as u32 * 10_000 + month * 100 + day
}

pub(crate) const fn day_of_stamp(stamp: u32) -> i64 {
    days_from_civil((stamp / 10_000) as i64, stamp / 100 % 100, stamp % 100)
}

pub(crate) const fn month_day(days: i64) -> u32 {
    let (_, month, day) = civil_from_days(days);
    month * 100 + day
}

pub(crate) const fn year(days: i64) -> i64 {
    civil_from_days(days).0
}
