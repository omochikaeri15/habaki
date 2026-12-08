use std::sync::OnceLock;

use proxy::log;

use crate::common::calendar;

const BANNERS: &str = include_str!("../../../embed/tables/banners.tsv");
const CAPSULES: &str = include_str!("../../../embed/tables/capsules.tsv");
const COLLABS: &str = include_str!("../../../embed/tables/collabs.tsv");
const RECURRING: &str = include_str!("../../../embed/tables/recurring.tsv");
const BUNDLES: &str = include_str!("../../../embed/tables/bundles.tsv");
const GATYA: &str = include_str!("../../../embed/tables/gatya.tsv");
const LOGINS: &str = include_str!("../../../embed/tables/logins.tsv");
const MEOWNESDAY: &str = include_str!("../../../embed/tables/meownesday.tsv");
const MISSIONS: &str = include_str!("../../../embed/tables/missions.tsv");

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
    pub(super) kind: Kind,
    pub(crate) set: u32,
    pub(crate) alternate: Option<u32>,
    pub(crate) rates: [u32; 5],
}

pub(crate) struct Capsule {
    pub(super) kind: Kind,
    pub(super) sets: Vec<u32>,
    pub(super) rates: [u32; 5],
}

pub(crate) struct Collab {
    pub(super) name: &'static str,
    pub(super) steady: Vec<u32>,
    pub(super) rotate: Vec<u32>,
}

#[derive(Clone, Copy)]
pub(crate) struct Window {
    pub(super) start: i64,
    pub(super) start_time: u32,
    pub(super) end: i64,
    pub(super) end_time: u32,
}

pub(crate) struct Bundle {
    pub(super) kind: Kind,
    pub(super) windows: Vec<Window>,
    pub(super) tail: &'static str,
}

pub(crate) struct Login {
    pub(super) kind: Kind,
    pub(super) id: u32,
}

pub(crate) struct Tables {
    pub(crate) banners: Vec<Banner>,
    pub(super) capsules: Vec<Capsule>,
    pub(super) collabs: Vec<Collab>,
    pub(super) recurring: Vec<&'static str>,
    pub(super) bundles: Vec<Bundle>,
    pub(super) gatya: Vec<&'static str>,
    pub(super) logins: Vec<Login>,
    pub(super) meownesday: Vec<Vec<i32>>,
    pub(super) missions: Vec<&'static str>,
}

static CATALOG: OnceLock<Tables> = OnceLock::new();

pub(crate) fn tables() -> &'static Tables {
    CATALOG.get_or_init(|| Tables {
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

fn kind(label: &'static str) -> Option<Kind> {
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
