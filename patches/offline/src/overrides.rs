use std::ops::Range;

use proxy::{log, packs, report};

use super::calendar::{self, Now};

const DEFAULT_RATES: [u32; 5] = [0, 7000, 2500, 500, 0];
const WEEKDAYS: [&str; 7] = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];
const LOGINS: [Range<u32>; 2] = [900..1000, 35_000..100_000];
const DAY: i64 = 1440;
const MIDNIGHT: u32 = 2400;
const BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const PRIME: u64 = 0x0100_0000_01b3;
const FEEDS: [&str; 7] = ["banner.tsv", "event.tsv", "mission.tsv", "bonus.tsv", "login.tsv", "boost.tsv", "news.tsv"];
const RARE_SLOTS: u32 = 6;
const DEFAULT: &str = "default";
pub(crate) const STARTER_SLOTS: u8 = 0b1111;

#[derive(Clone, Copy)]
pub(crate) enum When {
    Once(i64, i64),
    Yearly(u32, u32),
    Monthly(u32, u32),
    Weekly(u8),
    Always,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Perk {
    Meownesday,
    Energy,
    Xp,
    Treasure,
}

#[derive(Clone, Copy)]
pub(crate) enum Prize {
    Item,
    Unit,
    Form,
    Orb,
}

pub(crate) struct Reward {
    pub(crate) prize: Prize,
    pub(crate) id: u32,
    pub(crate) amount: u32,
}

pub(crate) enum Choice {
    Reward(Reward),
    Picture(u32),
}

pub(crate) struct Icon {
    pub(crate) text: String,
    pub(crate) choice: Option<Choice>,
}

#[derive(Clone, Copy)]
pub(crate) enum Drawing {
    Plain,
    Guaranteed,
    StepUp,
    GuaranteedLast(i64),
}

pub(crate) enum Content {
    Banner { slot: usize, set: u32, rates: [u32; 5], text: String, draw: Drawing },
    Capsule { position: usize, set: u32, rates: [u32; 5] },
    NoGacha { text: String },
    Normal,
    Default,
    Ids(Vec<u32>),
    Login(u32),
    Bonus { perk: Perk, maps: Vec<i32> },
    Special { slots: u8 },
    Gift { rewards: Vec<Reward>, title: String, body: String, icon: Option<Icon> },
    News { title: String, body: String, shows: u32 },
}

#[derive(Clone, Copy)]
pub(crate) struct Hours {
    pub(crate) from: u32,
    pub(crate) to: u32,
}

pub(crate) struct Entry {
    pub(crate) when: When,
    pub(crate) hours: Vec<Hours>,
    pub(crate) content: Content,
    pub(crate) key: u64,
    pub(crate) line: usize,
}

pub(crate) struct Overrides {
    pub(crate) banners: Option<Vec<Entry>>,
    pub(crate) events: Option<Vec<Entry>>,
    pub(crate) logins: Option<Vec<Entry>>,
    pub(crate) bonuses: Option<Vec<Entry>>,
    pub(crate) missions: Option<Vec<Entry>>,
}

pub(crate) fn load() -> Overrides {
    Overrides {
        banners: read("banner.tsv", banner),
        events: read("event.tsv", listed),
        logins: read("login.tsv", login),
        bonuses: bonuses(),
        missions: read("mission.tsv", listed),
    }
}

pub(crate) fn bonuses() -> Option<Vec<Entry>> {
    read("bonus.tsv", bonus)
}

pub(crate) fn gifts() -> Option<Vec<Entry>> {
    read("gift.tsv", gift)
}

pub(crate) fn news() -> Option<Vec<Entry>> {
    read("news.tsv", notice)
}

pub(crate) fn hash(state: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(state, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(PRIME))
}

pub(crate) fn fingerprint(identity: &[u8]) -> u64 {
    let start = hash(hash(BASIS, &(identity.len() as u64).to_le_bytes()), identity);

    FEEDS.iter().fold(start, |state, name| {
        let named = hash(state, name.as_bytes());
        packs::read(name).map_or_else(|| hash(named, &[0]), |bytes| hash(hash(hash(named, &[1]), &(bytes.len() as u64).to_le_bytes()), &bytes))
    })
}

fn read(name: &str, content: fn(&[&str]) -> Option<Content>) -> Option<Vec<Entry>> {
    let text = String::from_utf8_lossy(&packs::read(name)?).into_owned();
    let entries: Vec<Entry> = text
        .trim_start_matches('\u{feff}')
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty() && !line.trim_start().starts_with('#'))
        .filter_map(|(number, line)| {
            let cells: Vec<&str> = line.split('\t').map(str::trim).collect();
            parsed(&cells, content)
                .map(|(when, hours, content)| Entry { when, hours, content, key: hash(BASIS, line.trim().as_bytes()), line: number + 1 })
                .inspect_err(|reason| {
                    log::warn(&format!("offline: {name} line {} was skipped: {line}", number + 1));
                    report::skipped(name, number + 1, reason);
                })
                .ok()
        })
        .collect();

    log::info(&format!("offline: {name} found, {} of its lines are used", entries.len()));
    Some(entries)
}

fn parsed(cells: &[&str], content: fn(&[&str]) -> Option<Content>) -> Result<(When, Vec<Hours>, Content), &'static str> {
    let ([repeat, cell], rest) = cells.split_first_chunk::<2>().ok_or("needs a repeat and a when column")?;
    let (when, hours) = timing(repeat, cell).ok_or("its repeat or when could not be read")?;
    let content = content(rest).ok_or("its columns after when could not be read")?;

    if matches!(content, Content::Default) && !hours.is_empty() {
        return Err("default takes no hours");
    }
    Ok((when, hours, content))
}

fn timing(repeat: &str, cell: &str) -> Option<(When, Vec<Hours>)> {
    let Some(colon) = cell.find(':') else {
        return Some((when(repeat, cell)?, Vec::new()));
    };

    let split = cell[..colon].rfind(char::is_whitespace)?;
    let when = when(repeat, cell[..split].trim())?;
    let hours = cell[split..].split(',').map(|window| hours(window.trim())).collect::<Option<Vec<Hours>>>()?;

    clockable(when).then_some((when, hours))
}

fn hours(window: &str) -> Option<Hours> {
    let (from, to) = window.split_once('-')?;
    let (from, to) = (clock(from.trim())?, clock(to.trim())?);

    (from < to).then_some(Hours { from, to })
}

fn clock(text: &str) -> Option<u32> {
    let (hour, minute) = text.split_once(':').filter(|(_, minute)| minute.len() == 2)?;
    let (hour, minute): (u32, u32) = (hour.parse().ok()?, minute.parse().ok()?);

    (hour <= 24 && minute < 60).then(|| hour * 100 + minute).filter(|value| *value <= MIDNIGHT)
}

fn clockable(when: When) -> bool {
    let date = |stamp: u32| (1..=12).contains(&(stamp / 100)) && (1..=31).contains(&(stamp % 100));

    match when {
        When::Monthly(from, to) => 1 <= from && from <= to && to <= 31,
        When::Yearly(from, to) => date(from) && date(to),
        When::Once(..) | When::Weekly(_) | When::Always => true,
    }
}

fn when(repeat: &str, range: &str) -> Option<When> {
    let pair = |range: &str| -> Option<(u32, u32)> {
        let (from, to) = range.split_once('-')?;
        Some((from.parse().ok()?, to.parse().ok()?))
    };

    match repeat {
        "once" => pair(range).map(|(from, to)| When::Once(calendar::day_of_stamp(from), calendar::day_of_stamp(to) + 1)),
        "yearly" => pair(range).map(|(from, to)| When::Yearly(from, to)),
        "monthly" => pair(range).map(|(from, to)| When::Monthly(from, to)),
        "weekly" => range
            .split(',')
            .map(|day| WEEKDAYS.iter().position(|name| *name == day.trim().to_ascii_lowercase()).map(|bit| 1u8 << bit))
            .try_fold(0u8, |mask, bit| bit.map(|bit| mask | bit))
            .map(When::Weekly),
        "always" => Some(When::Always),
        _ => None,
    }
}

fn listed(cells: &[&str]) -> Option<Content> {
    match *cells.first()? {
        DEFAULT => Some(Content::Default),
        cell => ids(cell).map(Content::Ids),
    }
}

fn ids(cell: &str) -> Option<Vec<u32>> {
    cell.split(',').map(|id| id.trim().parse().ok()).collect()
}

fn rates(cell: Option<&&str>) -> Option<[u32; 5]> {
    cell.filter(|cell| !cell.is_empty() && **cell != "-").map_or(Some(DEFAULT_RATES), |cell| ids(cell)?.try_into().ok())
}

fn text(cell: Option<&&str>) -> String {
    cell.map_or_else(String::new, |cell| (*cell).to_owned())
}

fn banner(cells: &[&str]) -> Option<Content> {
    match *cells.first()? {
        "none" => Some(Content::NoGacha { text: text(cells.get(1)) }),
        "normal" => Some(Content::Normal),
        DEFAULT => Some(Content::Default),
        "banner" => Some(Content::Banner { slot: cells.get(1)?.parse().ok()?, set: cells.get(2)?.parse().ok()?, rates: rates(cells.get(3))?, text: text(cells.get(4).filter(|cell| **cell != "-")), draw: drawing(cells.get(5))? }),
        "capsule" => Some(Content::Capsule { position: cells.get(1)?.parse().ok()?, set: cells.get(2)?.parse().ok()?, rates: rates(cells.get(3))? }),
        _ => None,
    }
}

fn drawing(cell: Option<&&str>) -> Option<Drawing> {
    match cell.copied().unwrap_or("") {
        "" | "-" | "plain" => Some(Drawing::Plain),
        "guaranteed" => Some(Drawing::Guaranteed),
        "stepup" => Some(Drawing::StepUp),
        other => other.strip_prefix("guaranteed:")?.trim().parse().ok().filter(|days| *days > 0).map(Drawing::GuaranteedLast),
    }
}

fn login(cells: &[&str]) -> Option<Content> {
    match *cells.first()? {
        DEFAULT => Some(Content::Default),
        cell => cell.parse().ok().filter(|id| LOGINS.iter().any(|range| range.contains(id))).map(Content::Login),
    }
}

fn gift(cells: &[&str]) -> Option<Content> {
    let rewards = cells.first()?.split(',').map(|part| reward(part.trim())).collect::<Option<Vec<Reward>>>()?;

    Some(Content::Gift { rewards, title: text(cells.get(1)), body: text(cells.get(2)), icon: icon(cells.get(3)) })
}

fn notice(cells: &[&str]) -> Option<Content> {
    let title = cells.first().filter(|cell| !cell.is_empty())?;
    let shows = cells.get(2).filter(|cell| !cell.is_empty() && **cell != "-").map_or(Some(1), |cell| cell.parse::<u32>().ok().filter(|shows| i32::try_from(*shows).is_ok()))?;

    Some(Content::News { title: (*title).to_owned(), body: text(cells.get(1).filter(|cell| **cell != "-")), shows })
}

fn icon(cell: Option<&&str>) -> Option<Icon> {
    let cell = cell.copied().filter(|cell| !cell.is_empty() && *cell != "-")?;
    let choice = match cell.split_once(':') {
        Some(("picture", number)) => number.trim().parse().ok().map(Choice::Picture),
        _ => reward(cell).filter(|_| cell.matches(':').count() == 1).map(Choice::Reward),
    };

    Some(Icon { text: cell.to_owned(), choice })
}

fn reward(text: &str) -> Option<Reward> {
    let mut parts = text.split(':').map(str::trim);
    let prize = match parts.next()? {
        "item" => Prize::Item,
        "unit" => Prize::Unit,
        "form" => Prize::Form,
        "orb" => Prize::Orb,
        _ => return None,
    };
    let id = parts.next()?.parse().ok()?;
    let amount = parts.next().map_or(Some(1), |amount| amount.parse::<i32>().ok().filter(|amount| *amount > 0).map(i32::unsigned_abs))?;

    parts.next().is_none().then_some(Reward { prize, id, amount })
}

fn slots(cell: Option<&&str>) -> Option<u8> {
    cell.filter(|cell| !cell.is_empty() && **cell != "-").map_or(Some(STARTER_SLOTS), |cell| {
        cell.split(',').map(|slot| slot.trim().parse::<u32>().ok().filter(|slot| *slot < RARE_SLOTS)).try_fold(0u8, |mask, slot| slot.map(|slot| mask | 1 << slot))
    })
}

fn bonus(cells: &[&str]) -> Option<Content> {
    let perk = match *cells.first()? {
        "special" => return slots(cells.get(1)).map(|slots| Content::Special { slots }),
        DEFAULT => return Some(Content::Default),
        "meownesday" => Perk::Meownesday,
        "energy" => Perk::Energy,
        "xp" => Perk::Xp,
        "treasure" => Perk::Treasure,
        _ => return None,
    };
    let maps = cells.get(1).filter(|cell| !cell.is_empty() && **cell != "-").map_or(Some(Vec::new()), |cell| cell.split(',').map(|id| id.trim().parse().ok()).collect())?;

    Some(Content::Bonus { perk, maps })
}

impl Entry {
    pub(crate) fn span(&self, now: Now) -> Option<(i64, i64)> {
        match (self.hours.is_empty(), self.when) {
            (true, when) => when.run(calendar::game_day(now)),
            (false, When::Once(..)) => self.when.run(now.day),
            (false, _) => When::Always.run(now.day),
        }
    }

    pub(crate) fn occurrences(&self, now: Now) -> Vec<(i64, i64)> {
        if self.hours.is_empty() {
            let switch = minutes(calendar::SWITCH);
            return self.when.run(calendar::game_day(now)).map(|(start, end)| (start * DAY + switch, end * DAY + switch)).into_iter().collect();
        }

        if self.when.run(now.day).is_none() {
            return Vec::new();
        }

        self.hours.iter().filter(|hours| hours.from <= now.hhmm && now.hhmm < hours.to).map(|hours| (now.day * DAY + minutes(hours.from), now.day * DAY + minutes(hours.to))).collect()
    }
}

pub(crate) const fn minutes(hhmm: u32) -> i64 {
    (hhmm / 100 * 60 + hhmm % 100) as i64
}

impl When {
    pub(crate) fn run(self, day: i64) -> Option<(i64, i64)> {
        match self {
            When::Once(start, end) => (start <= day && day < end).then_some((start, end)),
            When::Always => Some((day - 1, day + 365)),
            When::Weekly(mask) => (mask & (1 << (day + 4).rem_euclid(7)) != 0).then_some((day, day + 1)),
            When::Monthly(from, to) => {
                let (year, month, date) = calendar::civil_from_days(day);
                (from <= date && date <= to).then(|| (calendar::days_from_civil(year, month, from), calendar::days_from_civil(year, month, to) + 1))
            }
            When::Yearly(from, to) => {
                let year = calendar::year(day);
                [year - 1, year].into_iter().find_map(|first| {
                    let start = calendar::days_from_civil(first, from / 100, from % 100);
                    let last_year = if to < from { first + 1 } else { first };
                    let end = calendar::days_from_civil(last_year, to / 100, to % 100) + 1;
                    (start <= day && day < end).then_some((start, end))
                })
            }
        }
    }
}
