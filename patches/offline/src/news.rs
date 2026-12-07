use std::mem;

use libc::{localtime_r, mktime, tm};

use proxy::{log, report};

use super::{
    calendar::{self, EPOCH, Now, SWITCH},
    overrides::{self, Content, Entry, When},
    page::{self, Page, escape},
};

const FILE: &str = "news.tsv";
const DAY: i64 = 1440;
const AHEAD: i64 = 3;
const TRIES: usize = 3;
const VERSION: u32 = 1;
const NEWEST: u32 = 999_999;
const UPDATED: &str = "2020-01-01 00:00:00";
const PLACEMENT: &str = "announcement";
const ASSET: &str = "file:///android_asset";
const HEAD: &str = "data:text/html;base64,";
const BREAK: &str = "<br>";
const STYLE: &str = "*{margin:0;padding:0;box-sizing:border-box}html,body{height:100%}body{font-family:sans-serif;line-height:1.5em;font-size:12px;text-align:center;background:#000}h2{font-size:140%;font-weight:bold;color:#fff;padding:7px 10px;background:#000}article{text-align:left;margin:0 auto;max-width:640px}.block{padding:10px;position:relative;background:#fff}";

struct Notice<'a> {
    code: u64,
    start: i64,
    end: Option<i64>,
    entry: &'a Entry,
}

pub(super) fn notices() -> Option<String> {
    let entries = overrides::news()?;
    let listed: Vec<String> = upcoming(&entries, calendar::now()).iter().filter_map(notice).collect();

    log::info(&format!("offline: {FILE} gives the main menu {} notices for the next {AHEAD} days", listed.len()));
    Some(format!(r#"{{"header":"event","version":{VERSION},"notice":{{"update":"{UPDATED}","data":[{}]}}}}"#, listed.join(",")))
}

pub(super) fn page(url: &str) -> Option<Page> {
    let local = url.strip_prefix(ASSET).filter(|local| local.strip_prefix(HEAD).is_some_and(|data| !data.is_empty() && data.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'='))))?;

    Some(Page { url: local.to_owned(), batches: Vec::new() })
}

fn upcoming(entries: &[Entry], now: Now) -> Vec<Notice<'_>> {
    let minute = now.day * DAY + overrides::minutes(now.hhmm);
    let mut notices: Vec<Notice> = Vec::new();

    for entry in entries {
        let runs: Vec<(i64, Option<i64>)> = match (entry.when, entry.hours.is_empty()) {
            (When::Always, true) => vec![(EPOCH * DAY + overrides::minutes(SWITCH), None)],
            _ => probes(entry, now).into_iter().flat_map(|probe| entry.occurrences(probe)).filter(|(_, end)| *end > minute).map(|(start, end)| (start, Some(end))).collect(),
        };

        for (start, end) in runs {
            let code = overrides::hash(entry.key, &start.to_le_bytes());
            if !notices.iter().any(|notice| notice.code == code) {
                notices.push(Notice { code, start, end, entry });
            }
        }
    }

    notices
}

fn probes(entry: &Entry, now: Now) -> Vec<Now> {
    (0..AHEAD)
        .flat_map(|ahead| {
            let day = now.day + ahead;
            if entry.hours.is_empty() { vec![Now { day, hhmm: now.hhmm }] } else { entry.hours.iter().map(|hours| Now { day, hhmm: hours.from }).collect() }
        })
        .collect()
}

fn notice(notice: &Notice) -> Option<String> {
    let Content::News { title, body, shows } = &notice.entry.content else {
        return None;
    };

    let Some(start) = date(notice.start) else {
        log::warn(&format!("offline: {FILE} line {} starts at a time this device cannot tell; that notice is left out", notice.entry.line));
        report::skipped(FILE, notice.entry.line, "its start is a time this device cannot tell");
        return None;
    };
    let end = notice.end.and_then(date).map_or_else(String::new, |end| format!(r#""end":"{end}","#));
    let url = page::build(&format!("news page {:016x}", notice.code), |_| render(title, body)).url;

    Some(format!(
        r#"{{"id":"{:016x}","url":"{url}","placement":"{PLACEMENT}","start":"{start}",{end}"frequency":{{"interval":0,"limit":{shows}}},"requirements":{{"platform":{{"android":true}},"appversion":{{"min":0,"max":{NEWEST}}}}}}}"#,
        notice.code
    ))
}

fn render(title: &str, body: &str) -> String {
    let text = body.split(BREAK).map(escape).collect::<Vec<String>>().join(BREAK);
    let block = if text.is_empty() { text } else { format!("<div class=\"block\"><p>{text}</p></div>") };

    format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0, maximum-scale=1.0, user-scalable=0\"><style>{STYLE}</style></head><body><article><h2>{}</h2>{block}</article></body></html>",
        escape(title)
    )
}

fn date(minute: i64) -> Option<String> {
    let (year, month, day) = calendar::civil_from_days(minute.div_euclid(DAY));
    let of_day = minute.rem_euclid(DAY);
    let mut wall: tm = unsafe { mem::zeroed() };
    wall.tm_year = i32::try_from(year - 1900).ok()?;
    wall.tm_mon = i32::try_from(month).ok()? - 1;
    wall.tm_mday = i32::try_from(day).ok()?;
    wall.tm_hour = i32::try_from(of_day / 60).ok()?;
    wall.tm_min = i32::try_from(of_day % 60).ok()?;
    wall.tm_isdst = -1;

    let at = unsafe { mktime(&raw mut wall) };
    if at == -1 {
        return None;
    }

    let mut guess = at;
    let mut plain = None;
    for _ in 0..TRIES {
        let mut read: tm = unsafe { mem::zeroed() };
        if unsafe { localtime_r(&raw const guess, &raw mut read) }.is_null() {
            break;
        }

        let text = format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", read.tm_year + 1900, read.tm_mon + 1, read.tm_mday, read.tm_hour, read.tm_min, read.tm_sec);
        read.tm_isdst = 0;
        let seen = unsafe { mktime(&raw mut read) };
        if seen == at {
            return Some(text);
        }

        plain = plain.or(Some(text));
        let Some(next) = at.checked_sub(seen).and_then(|late| guess.checked_add(late)).filter(|_| seen != -1) else {
            break;
        };
        guess = next;
    }

    plain
}
