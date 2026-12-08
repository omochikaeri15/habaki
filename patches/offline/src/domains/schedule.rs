pub(crate) mod catalog;
mod collabs;
mod gatya;
mod item;
mod sale;
mod seasons;

use std::fmt::{self, Display, Formatter, Write};

use crate::common::{calendar::{self, Now, SWITCH}, overrides::{Areas, Content, Entry, Hours, When}};

use catalog::{Window, tables};
use collabs::{collab_names, rolled};
use seasons::season_spans;

const VERSION: &str = "150700\t999999\t0";
const FIRST: i64 = calendar::day_of_stamp(20_200_101);
const LOOKAHEAD: i64 = 30;
const ENDLESS: i64 = 365;
pub(crate) const COLLAB_SWITCH: &str = "collab:";
pub(crate) const SEASON_SWITCH: &str = "season:";
const WEDNESDAY: i64 = 3;
const MIDNIGHT: u32 = 2400;
const RAINY: &str = "rainy-season";

pub(crate) struct Files {
    pub(super) sale: String,
    pub(super) gatya: String,
}

#[derive(Clone, Copy)]
pub(crate) struct Boosts<'a> {
    pub(crate) ticket: bool,
    pub(crate) club: bool,
    pub(crate) collabs: bool,
    pub(crate) fests: bool,
    pub(crate) meow_meow: bool,
    pub(crate) wednesday: bool,
    pub(crate) comeback: bool,
    pub(crate) off: &'a [String],
}

impl Boosts<'_> {
    pub(crate) const ALL: Boosts<'static> = Boosts { ticket: true, club: true, collabs: true, fests: true, meow_meow: true, wednesday: true, comeback: true, off: &[] };

    fn collab(&self, name: &str) -> bool {
        self.collabs && !self.listed(COLLAB_SWITCH, name)
    }

    fn season(&self, name: &str) -> bool {
        !self.listed(SEASON_SWITCH, name)
    }

    fn listed(&self, kind: &str, name: &str) -> bool {
        self.off.iter().any(|entry| entry.strip_prefix(kind) == Some(name))
    }
}

#[derive(Clone, Copy)]
struct Clock<'a> {
    when: When,
    hours: &'a [Hours],
}

impl Display for Clock<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self.when {
            When::Yearly(from, to) => write!(formatter, "1\t{from}\t0\t{to}\t{MIDNIGHT}\t0\t0")?,
            When::Monthly(from, to) => {
                write!(formatter, "0\t{}", to + 1 - from)?;
                for day in from..=to {
                    write!(formatter, "\t{day}")?;
                }
                write!(formatter, "\t0")?;
            }
            When::Weekly(mask) => write!(formatter, "0\t0\t{mask}")?,
            When::Once(..) | When::Always => write!(formatter, "0\t0\t0")?,
        }

        write!(formatter, "\t{}", self.hours.len())?;
        for hours in self.hours {
            write!(formatter, "\t{}\t{}", hours.from, hours.to)?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
struct Timed<'a> {
    run: Run,
    clock: Option<Clock<'a>>,
}

impl Timed<'_> {
    fn header(self) -> Window {
        match self.clock {
            Some(_) => Window { start: self.run.start, start_time: 0, end: self.run.end, end_time: 0 },
            None => span(self.run),
        }
    }
}

#[derive(Clone, Copy)]
struct Run {
    start: i64,
    end: i64,
}

pub(super) fn generate(local: Now, overrides: &Areas, boosts: Boosts) -> Files {
    let now = game_day(local);
    let catalog = tables();
    let collabs = rolled(catalog, (now, local), overrides, boosts);
    let spans = season_spans(catalog, boosts);

    Files { sale: sale::rows(catalog, (now, local), &collabs, &spans, overrides), gatya: gatya::rows(catalog, (now, local), &collabs, &spans, (overrides, boosts.fests)) }
}

pub(crate) fn collab_known(name: &str) -> bool {
    collab_names(tables()).contains(&name)
}

pub(crate) fn season_known(name: &str) -> bool {
    season_spans(tables(), Boosts::ALL).holds(name)
}

pub(super) fn items(local: Now, overrides: &Areas, boosts: Boosts) -> String {
    item::rows(local, overrides, boosts)
}

fn game_day(now: Now) -> Now {
    Now { day: calendar::game_day(now), ..now }
}

fn active(entries: &[Entry], local: Now) -> impl Iterator<Item = (&Content, Timed<'_>)> {
    entries.iter().filter_map(move |entry| {
        let clock = (!entry.hours.is_empty()).then_some(Clock { when: entry.when, hours: &entry.hours });
        entry.span(local).map(|(start, end)| (&entry.content, Timed { run: Run { start, end }, clock }))
    })
}

fn kept(area: Option<&[Entry]>, local: Now) -> bool {
    area.is_none_or(|entries| active(entries, local).any(|(content, _)| matches!(content, Content::Default)))
}

fn wrap(rows: String) -> String {
    format!("[start]\n{rows}[end]")
}

fn span(run: Run) -> Window {
    Window { start: run.start, start_time: SWITCH, end: run.end, end_time: SWITCH }
}

fn ids<T: Display>(ids: &[T]) -> String {
    timed_ids(None, ids)
}

fn timed_ids<T: Display>(clock: Option<Clock>, ids: &[T]) -> String {
    let mut tail = format!("{VERSION}\t{}\t{}", subs(clock), ids.len());
    for id in ids {
        let _ = write!(tail, "\t{id}");
    }
    tail
}

fn subs(clock: Option<Clock>) -> String {
    clock.map_or_else(|| "0".to_owned(), |clock| format!("1\t{clock}"))
}

fn dated(rows: &mut String, window: Window, tail: &str) {
    let _ = writeln!(rows, "{}\t{}\t{}\t{}\t{tail}", calendar::stamp(window.start), window.start_time, calendar::stamp(window.end), window.end_time);
}
