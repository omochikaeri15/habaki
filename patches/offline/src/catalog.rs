use std::sync::OnceLock;

use proxy::log;

use super::calendar;

const BANNERS: &str = include_str!("../data/banners.tsv");
const CAPSULES: &str = include_str!("../data/capsules.tsv");
const COLLABS: &str = include_str!("../data/collabs.tsv");
const RECURRING: &str = include_str!("../data/recurring.tsv");
const BUNDLES: &str = include_str!("../data/bundles.tsv");
const GATYA: &str = include_str!("../data/gatya.tsv");
const LOGINS: &str = include_str!("../data/logins.tsv");
const MEOWNESDAY: &str = include_str!("../data/meownesday.tsv");
const MISSIONS: &str = include_str!("../data/missions.tsv");

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Base,
    Event,
    Fest,
    Permanent,
    Season(&'static str),
    Collab(&'static str),
    Periodic,
    Yearly,
    Mission,
}

pub(crate) struct Banner {
    pub(crate) kind: Kind,
    pub(crate) set: u32,
    pub(crate) alternate: Option<u32>,
    pub(crate) rates: [u32; 5],
}

pub(crate) struct Capsule {
    pub(crate) kind: Kind,
    pub(crate) sets: Vec<u32>,
    pub(crate) rates: [u32; 5],
}

pub(crate) struct Collab {
    pub(crate) name: &'static str,
    pub(crate) steady: Vec<u32>,
    pub(crate) rotate: Vec<u32>,
}

#[derive(Clone, Copy)]
pub(crate) struct Window {
    pub(crate) start: i64,
    pub(crate) start_time: u32,
    pub(crate) end: i64,
    pub(crate) end_time: u32,
}

pub(crate) struct Bundle {
    pub(crate) kind: Kind,
    pub(crate) windows: Vec<Window>,
    pub(crate) tail: &'static str,
}

pub(crate) struct Login {
    pub(crate) kind: Kind,
    pub(crate) id: u32,
}

pub(crate) struct Catalog {
    pub(crate) banners: Vec<Banner>,
    pub(crate) capsules: Vec<Capsule>,
    pub(crate) collabs: Vec<Collab>,
    pub(crate) recurring: Vec<&'static str>,
    pub(crate) bundles: Vec<Bundle>,
    pub(crate) gatya: Vec<&'static str>,
    pub(crate) logins: Vec<Login>,
    pub(crate) meownesday: Vec<Vec<i32>>,
    pub(crate) missions: Vec<&'static str>,
}

static CATALOG: OnceLock<Catalog> = OnceLock::new();

pub(crate) fn catalog() -> &'static Catalog {
    CATALOG.get_or_init(|| Catalog {
        banners: rows(BANNERS, banner),
        capsules: rows(CAPSULES, capsule),
        collabs: rows(COLLABS, collab),
        recurring: RECURRING.lines().filter(|line| !line.is_empty()).collect(),
        bundles: rows(BUNDLES, bundle),
        gatya: GATYA.lines().filter(|line| !line.is_empty()).collect(),
        logins: rows(LOGINS, login),
        meownesday: rows(MEOWNESDAY, |line| line.split(',').map(|id| id.parse().ok()).collect()),
        missions: MISSIONS.lines().filter(|line| !line.is_empty()).collect(),
    })
}

fn rows<T>(text: &'static str, parse: fn(&'static str) -> Option<T>) -> Vec<T> {
    text.lines()
        .filter(|line| !line.is_empty())
        .filter_map(|line| {
            let parsed = parse(line);
            if parsed.is_none() {
                log::error(&format!("offline: a catalog row could not be read: {line}"));
            }
            parsed
        })
        .collect()
}

pub(crate) fn kind(label: &'static str) -> Option<Kind> {
    match label {
        "b" => Some(Kind::Base),
        "f" => Some(Kind::Fest),
        "p" => Some(Kind::Permanent),
        "r" => Some(Kind::Periodic),
        "y" => Some(Kind::Yearly),
        "m" => Some(Kind::Mission),
        _ if label == "e" || label.starts_with("e-") => Some(Kind::Event),
        _ => label
            .strip_prefix("s-")
            .map(Kind::Season)
            .or_else(|| label.strip_prefix("c-").map(Kind::Collab)),
    }
}

fn numbers(cell: &str) -> Option<Vec<u32>> {
    if cell == "-" {
        return Some(Vec::new());
    }

    cell.split(',').map(|part| part.parse().ok()).collect()
}

fn rates(cell: &str) -> Option<[u32; 5]> {
    numbers(cell)?.try_into().ok()
}

fn banner(line: &'static str) -> Option<Banner> {
    let cells: Vec<&'static str> = line.split('\t').collect();

    Some(Banner {
        kind: kind(cells.first()?)?,
        set: cells.get(1)?.parse().ok()?,
        alternate: cells.get(2)?.parse().ok(),
        rates: rates(cells.get(3)?)?,
    })
}

fn capsule(line: &'static str) -> Option<Capsule> {
    let cells: Vec<&'static str> = line.split('\t').collect();

    Some(Capsule { kind: kind(cells.first()?)?, sets: numbers(cells.get(1)?)?, rates: rates(cells.get(2)?)? })
}

fn collab(line: &'static str) -> Option<Collab> {
    let cells: Vec<&'static str> = line.split('\t').collect();

    Some(Collab { name: cells.first()?.strip_prefix("c-")?, steady: numbers(cells.get(1)?)?, rotate: numbers(cells.get(2)?)? })
}

fn login(line: &'static str) -> Option<Login> {
    let (label, id) = line.split_once('\t')?;
    Some(Login { kind: kind(label)?, id: id.parse().ok()? })
}

fn bundle(line: &'static str) -> Option<Bundle> {
    let mut cells = line.splitn(3, '\t');
    let kind = kind(cells.next()?)?;
    let windows = cells.next()?.split(' ').map(window).collect::<Option<Vec<Window>>>()?;

    Some(Bundle { kind, windows, tail: cells.next()? })
}

fn window(text: &str) -> Option<Window> {
    let (start, end) = text.split_once('-')?;
    let (start, end): (u64, u64) = (start.parse().ok()?, end.parse().ok()?);

    Some(Window {
        start: calendar::day_of_stamp((start / 10_000) as u32),
        start_time: (start % 10_000) as u32,
        end: calendar::day_of_stamp((end / 10_000) as u32),
        end_time: (end % 10_000) as u32,
    })
}
