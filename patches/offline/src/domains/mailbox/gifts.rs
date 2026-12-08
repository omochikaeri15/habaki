use std::{
    fmt::Write,
    sync::{Mutex, OnceLock, PoisonError},
};

use proxy::{log, packs, report, save::Entry};

use crate::common::{calendar::{self, EPOCH, Now, SWITCH}, overrides::{self, Choice, Content, Prize, Reward, When}, screen};

use super::scene::{self, BAG, CAT, ROW, ROWS};

const DAY: i64 = 1440;
const FILE: &str = "gift.tsv";
const UNITS: &str = "unitbuy.csv";
const ORBS: &str = "equipmentlist.json";
const ITEM: u32 = 0;
const UNIT: u32 = 1;
const FORM: u32 = 3;
const ORB: u32 = 4;
const CODE: usize = 16;
const BREAK: &str = "<br>";
const BACKSLASH: char = '＼';

static CLAIMED: Entry = Entry::new("offline.gifts");
static PENDING: Mutex<Vec<u64>> = Mutex::new(Vec::new());
static UNIT_COUNT: OnceLock<usize> = OnceLock::new();
static ORB_COUNT: OnceLock<usize> = OnceLock::new();

struct Running<'a> {
    code: u64,
    start: i64,
    entry: &'a overrides::Entry,
}

pub(crate) fn list() -> String {
    let (seconds, now) = calendar::clock();
    let entries = overrides::gifts().unwrap_or_default();
    let claimed = claimed();
    let minute = now.day * DAY + overrides::minutes(now.hhmm);
    let aligned = seconds - seconds.rem_euclid(60);

    let mut pictures = Vec::new();
    let presents: Vec<String> = running(&entries, now)
        .iter()
        .filter(|gift| !claimed.contains(&gift.code))
        .filter_map(|gift| {
            let text = present(gift, aligned - (minute - gift.start) * 60)?;
            if let Some(number) = picture(gift.entry) {
                pictures.push((gift.code, number));
            }
            Some(text)
        })
        .collect();
    scene::choose(pictures);

    format!(r#"{{"presents":[{}]}}"#, presents.join(","))
}

pub(crate) fn count() -> usize {
    let entries = overrides::gifts().unwrap_or_default();
    let claimed = claimed();

    running(&entries, calendar::now()).iter().filter(|gift| !claimed.contains(&gift.code) && items(gift.entry).is_some()).count()
}

pub(crate) fn claim(code: &str) -> Option<u64> {
    let code = self::code(code)?;
    let entries = overrides::gifts().unwrap_or_default();
    let mut pending = PENDING.lock().unwrap_or_else(PoisonError::into_inner);

    let open = running(&entries, calendar::now()).iter().any(|gift| gift.code == code && items(gift.entry).is_some());
    if !open || claimed().contains(&code) || pending.contains(&code) {
        log::warn(&format!("offline: gift {code:016x} is not running or was already claimed; the claim is refused"));
        return None;
    }

    pending.push(code);
    Some(code)
}

pub(crate) fn record(code: u64) {
    PENDING.lock().unwrap_or_else(PoisonError::into_inner).retain(|pending| *pending != code);

    let mut kept = match overrides::gifts() {
        Some(entries) => {
            let live: Vec<u64> = running(&entries, calendar::now()).iter().map(|gift| gift.code).collect();
            claimed().into_iter().filter(|claimed| live.contains(claimed)).collect()
        }
        None => claimed(),
    };
    if !kept.contains(&code) {
        kept.push(code);
    }

    CLAIMED.write(&kept.iter().flat_map(|code| code.to_le_bytes()).collect::<Vec<u8>>());
    log::info(&format!("offline: gift {code:016x} was claimed; the game saves it with its rewards"));
}

pub(super) fn code(text: &str) -> Option<u64> {
    Some(text).filter(|text| text.len() == CODE && text.bytes().all(|b| b.is_ascii_hexdigit())).and_then(|text| u64::from_str_radix(text, 16).ok())
}

fn claimed() -> Vec<u64> {
    CLAIMED
        .read(|bytes| {
            let (codes, rest) = bytes.as_chunks::<8>();
            rest.is_empty().then(|| codes.iter().copied().map(u64::from_le_bytes).collect())
        })
        .unwrap_or_default()
}

fn running(entries: &[overrides::Entry], now: Now) -> Vec<Running<'_>> {
    let mut gifts: Vec<Running> = Vec::new();

    for entry in entries {
        let occurrences = match (entry.when, entry.hours.is_empty()) {
            (When::Always, true) => vec![EPOCH * DAY + overrides::minutes(SWITCH)],
            _ => entry.occurrences(now).into_iter().map(|(start, _)| start).collect(),
        };

        for start in occurrences {
            let code = overrides::hash(entry.key, &start.to_le_bytes());
            if !gifts.iter().any(|gift| gift.code == code) {
                gifts.push(Running { code, start, entry });
            }
        }
    }

    gifts
}

fn present(gift: &Running, created: i64) -> Option<String> {
    let Content::Gift { title, body, .. } = &gift.entry.content else {
        return None;
    };
    let items = items(gift.entry)?;

    let mut text = format!(r#"{{"presentCode":"{:016x}","title":"{}","body":"{}","clientVersion":0,"createdAt":{created},"items":["#, gift.code, escape(title), escape(&body.replace(BREAK, "\n")));
    for (index, (id, category, amount)) in items.iter().enumerate() {
        let comma = if index == 0 { "" } else { "," };
        let _ = write!(text, r#"{comma}{{"itemId":{id},"itemCategory":{category},"amount":{amount},"title":""}}"#);
    }
    text.push_str("]}");
    Some(text)
}

fn items(entry: &overrides::Entry) -> Option<Vec<(u32, u32, u32)>> {
    let Content::Gift { rewards, .. } = &entry.content else {
        return None;
    };

    rewards.iter().map(|reward| item(reward, entry.line)).collect()
}

fn picture(entry: &overrides::Entry) -> Option<i32> {
    let Content::Gift { icon: Some(icon), .. } = &entry.content else {
        return scene::usual();
    };

    let number = match &icon.choice {
        Some(Choice::Reward(reward)) => resolve(reward).and_then(|(id, _, _)| {
            scene::picture(match reward.prize {
                Prize::Item => id,
                Prize::Unit | Prize::Form => CAT,
                Prize::Orb => BAG,
            })
        }),
        Some(Choice::Picture(number)) => i32::try_from(*number).ok(),
        None => None,
    };

    if let Some(number) = number.filter(|number| scene::exists(*number)) {
        return Some(number);
    }

    log::warn(&format!("offline: gift.tsv asks for the picture {}, which this game does not have; that gift shows its usual picture", icon.text));
    scene::usual()
}

fn item(reward: &Reward, line: usize) -> Option<(u32, u32, u32)> {
    let found = resolve(reward);

    if found.is_none() {
        let kind = match reward.prize {
            Prize::Item => "item",
            Prize::Unit => "unit",
            Prize::Form => "form",
            Prize::Orb => "orb",
        };
        log::warn(&format!("offline: gift.tsv gives {kind} {}, which this game does not have; that gift is left out", reward.id));
        report::skipped(FILE, line, &format!("the game has no {kind} {}", reward.id));
    }
    found
}

fn resolve(reward: &Reward) -> Option<(u32, u32, u32)> {
    let id = reward.id;
    let within = |count: usize| usize::try_from(id).is_ok_and(|id| id < count);

    match reward.prize {
        Prize::Item => row(id).map(|row| (row, ITEM, reward.amount)),
        Prize::Unit => within(units()).then_some((id, UNIT, 1)),
        Prize::Form => within(units()).then_some((id, FORM, 1)),
        Prize::Orb => within(orbs()).then_some((id, ORB, reward.amount)),
    }
}

fn row(server: u32) -> Option<u32> {
    let (app, at) = screen::app().zip(screen::layout())?;
    let server = i32::try_from(server).ok()?;

    (0..ROWS).find(|row| unsafe { ((app + at.items + row * ROW) as *const i32).read() } == server).and_then(|row| u32::try_from(row).ok())
}

fn units() -> usize {
    measure(&UNIT_COUNT, UNITS, |text| text.lines().filter(|line| !line.trim().is_empty()).count())
}

fn orbs() -> usize {
    measure(&ORB_COUNT, ORBS, |text| {
        let mut depth = 0usize;
        let mut count = 0;
        for c in text.chars() {
            match c {
                '{' => {
                    if depth == 1 {
                        count += 1;
                    }
                    depth += 1;
                }
                '}' => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
        count
    })
}

fn measure(cell: &OnceLock<usize>, name: &str, count: fn(&str) -> usize) -> usize {
    if let Some(count) = cell.get() {
        return *count;
    }

    let Some(bytes) = packs::read(name) else {
        log::warn(&format!("offline: {name} could not be read from the game; gifts that need it are left out"));
        return 0;
    };
    *cell.get_or_init(|| count(&String::from_utf8_lossy(&bytes)))
}

fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push(BACKSLASH),
            '\n' => escaped.push_str("\\n"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(escaped, "\\u{:04x}", u32::from(c));
            }
            c => escaped.push(c),
        }
    }
    escaped
}
