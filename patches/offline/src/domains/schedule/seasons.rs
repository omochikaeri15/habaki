use proxy::log;

use crate::common::calendar::{self, SWITCH};

use super::{Boosts, RAINY, Run, catalog::{Kind, Tables}};

const SEASONS: &[(&str, u32, u32)] = &[
    ("lunar-new-year", 125, 215),
    ("spring", 310, 331),
    ("easter", 401, 420),
    (RAINY, 527, 610),
    ("june-bride", 701, 721),
    ("summer", 801, 915),
    ("halloween", 1020, 1115),
    ("christmas", 1201, 1226),
    ("new-year", 1225, 116),
];
const SEASON_MAPS: &str = include_str!("../../../embed/tables/seasons.tsv");

pub(super) struct Spans(Vec<(&'static str, u32, u32)>);

pub(super) fn season_spans(catalog: &Tables, boosts: Boosts) -> Spans {
    let mut spans: Vec<(&'static str, u32, u32)> = Vec::new();

    for bundle in &catalog.bundles {
        if let Kind::Season(name) = bundle.kind
            && name != RAINY
        {
            for window in &bundle.windows {
                let start = calendar::month_day(window.start);
                let end = calendar::month_day(window.end - i64::from(window.end_time <= SWITCH));
                match spans.iter_mut().find(|(season, _, _)| *season == name) {
                    Some(span) => *span = (name, span.1.min(start), span.2.max(end)),
                    None => spans.push((name, start, end)),
                }
            }
        }
    }

    let defaults: Vec<(&'static str, u32, u32)> = SEASONS.iter().filter(|(name, _, _)| !spans.iter().any(|(season, _, _)| season == name)).copied().collect();
    spans.extend(defaults);
    spans.retain(|(name, _, _)| boosts.season(name));
    Spans(spans)
}

impl Spans {
    pub(super) fn holds(&self, name: &str) -> bool {
        self.0.iter().any(|(season, _, _)| *season == name)
    }

    pub(super) fn run(&self, name: &str, day: i64) -> Option<Run> {
        let &(_, start, end) = self.0.iter().find(|(season, _, _)| *season == name)?;
        yearly(start, end, day)
    }

    pub(super) fn runs(&self, name: &str, view: Run) -> Vec<Run> {
        self.0.iter().find(|(season, _, _)| *season == name).map_or_else(Vec::new, |&(_, start, end)| yearly_runs(start, end, view))
    }
}

fn yearly(start: u32, end: u32, day: i64) -> Option<Run> {
    let year = calendar::year(day);

    [year - 1, year].into_iter().find_map(|first| {
        let from = calendar::days_from_civil(first, start / 100, start % 100);
        let to_year = if end < start { first + 1 } else { first };
        let to = calendar::days_from_civil(to_year, end / 100, end % 100) + 1;
        (from <= day && day < to).then_some(Run { start: from, end: to })
    })
}

fn yearly_runs(start: u32, end: u32, view: Run) -> Vec<Run> {
    let mut runs: Vec<Run> = (view.start..view.end).filter_map(|day| yearly(start, end, day)).collect();
    runs.dedup_by_key(|run| run.start);
    runs
}

pub(super) struct SeasonRow {
    pub(super) name: &'static str,
    part: Option<(u32, u32)>,
    pub(super) ids: Vec<u32>,
    pub(super) logins: Vec<u32>,
}

impl SeasonRow {
    pub(super) fn run(&self, spans: &Spans, day: i64) -> Option<Run> {
        self.part.filter(|_| spans.holds(self.name)).map_or_else(|| spans.run(self.name, day), |(start, end)| yearly(start, end, day))
    }

    pub(super) fn runs(&self, spans: &Spans, view: Run) -> Vec<Run> {
        self.part.filter(|_| spans.holds(self.name)).map_or_else(|| spans.runs(self.name, view), |(start, end)| yearly_runs(start, end, view))
    }
}

pub(super) fn season_rows() -> Vec<SeasonRow> {
    SEASON_MAPS
        .lines()
        .filter(|line| !line.is_empty())
        .filter_map(|line| {
            let parsed = season_row(line);
            if parsed.is_none() {
                log::error(&format!("offline: a season row could not be read: {line}"));
            }
            parsed
        })
        .collect()
}

fn season_row(line: &'static str) -> Option<SeasonRow> {
    let cells: Vec<&'static str> = line.split('\t').collect();
    let [label, part, maps, missions, logins] = cells.as_slice() else {
        return None;
    };
    let part = if *part == "-" {
        None
    } else {
        let (start, end) = part.split_once('-')?;
        Some((start.parse().ok()?, end.parse().ok()?))
    };
    let mut ids = id_list(maps)?;
    ids.extend(id_list(missions)?);

    Some(SeasonRow { name: label.strip_prefix("s-")?, part, ids, logins: id_list(logins)? })
}

fn id_list(cell: &str) -> Option<Vec<u32>> {
    if cell == "-" {
        return Some(Vec::new());
    }

    cell.split(',').map(|id| id.parse().ok()).collect()
}
