use std::ops::Range;

use proxy::{log, packs};

use super::calendar;

const DEFAULT_RATES: [u32; 5] = [0, 7000, 2500, 500, 0];
const WEEKDAYS: [&str; 7] = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];
const LOGINS: [Range<u32>; 2] = [900..1000, 35_000..100_000];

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

pub(crate) enum Content {
    Banner { slot: usize, set: u32, rates: [u32; 5], text: String },
    Capsule { position: usize, set: u32, rates: [u32; 5] },
    NoGacha { text: String },
    Normal,
    Ids(Vec<u32>),
    Login(u32),
    Bonus { perk: Perk, maps: Vec<i32> },
}

pub(crate) struct Entry {
    pub(crate) when: When,
    pub(crate) content: Content,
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
        events: read("event.tsv", |cells| ids(cells.first()?).map(Content::Ids)),
        logins: read("login.tsv", login),
        bonuses: read("bonus.tsv", bonus),
        missions: read("mission.tsv", |cells| ids(cells.first()?).map(Content::Ids)),
    }
}

fn read(name: &str, content: fn(&[&str]) -> Option<Content>) -> Option<Vec<Entry>> {
    let text = String::from_utf8_lossy(&packs::read(name)?).into_owned();
    let entries = text
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty() && !line.trim_start().starts_with('#'))
        .filter_map(|(number, line)| {
            let cells: Vec<&str> = line.split('\t').map(str::trim).collect();
            let entry = cells.split_first_chunk::<2>().and_then(|([repeat, range], rest)| Some(Entry { when: when(repeat, range)?, content: content(rest)? }));
            if entry.is_none() {
                log::warn(&format!("offline: {name} line {} was skipped: {line}", number + 1));
            }
            entry
        })
        .collect();

    log::info(&format!("offline: {name} found, it replaces the generated schedule it covers"));
    Some(entries)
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
        "banner" => Some(Content::Banner { slot: cells.get(1)?.parse().ok()?, set: cells.get(2)?.parse().ok()?, rates: rates(cells.get(3))?, text: text(cells.get(4)) }),
        "capsule" => Some(Content::Capsule { position: cells.get(1)?.parse().ok()?, set: cells.get(2)?.parse().ok()?, rates: rates(cells.get(3))? }),
        _ => None,
    }
}

fn login(cells: &[&str]) -> Option<Content> {
    let id = cells.first()?.parse().ok()?;
    LOGINS.iter().any(|range| range.contains(&id)).then_some(Content::Login(id))
}

fn bonus(cells: &[&str]) -> Option<Content> {
    let perk = match *cells.first()? {
        "meownesday" => Perk::Meownesday,
        "energy" => Perk::Energy,
        "xp" => Perk::Xp,
        "treasure" => Perk::Treasure,
        _ => return None,
    };
    let maps = cells.get(1).filter(|cell| !cell.is_empty() && **cell != "-").map_or(Some(Vec::new()), |cell| cell.split(',').map(|id| id.trim().parse().ok()).collect())?;

    Some(Content::Bonus { perk, maps })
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
