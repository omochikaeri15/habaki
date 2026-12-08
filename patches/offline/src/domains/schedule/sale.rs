use std::fmt::Write;

use crate::common::{calendar::{self, EPOCH, Now, SWITCH}, overrides::{Areas, Content, Entry, Perk}, random::Stream};

use super::{
    Clock, ENDLESS, RAINY, Run, WEDNESDAY, active,
    catalog::{Bundle, Kind, Tables, Window},
    collabs::CollabRun,
    dated, ids, kept,
    seasons::{Spans, season_rows},
    span, timed_ids, wrap,
};

const HORIZON: i64 = 14;
const EVENT_DAYS: i64 = 7;
const EVENT_LEAST: usize = 5;
const EVENT_SPREAD: usize = 6;
const EVENT_DROUGHT: i64 = 90;
const MISSION_ODDS: usize = 7;
const XP_ODDS: usize = 80;
const PERK_ODDS: usize = 14;
const XP_LENGTHS: [i64; 3] = [3, 4, 5];
const PERK_LENGTHS: [i64; 3] = [2, 3, 4];
const HALF_XP: i32 = 52;
const CLUB_SALE: &str = "106";
const HALF_ENERGY: i32 = 112;
const TREASURE: i32 = 102;
const PERKS: [(Perk, &str, usize, &[i64]); 3] = [(Perk::Energy, "half energy", PERK_ODDS, &PERK_LENGTHS), (Perk::Xp, "half xp", XP_ODDS, &XP_LENGTHS), (Perk::Treasure, "treasure", PERK_ODDS, &PERK_LENGTHS)];
const PERIOD_DEFAULT: i64 = 120;
const ROTATE_MINUTES: i64 = 240;

fn listed(rows: &mut String, area: Option<&[Entry]>, local: Now) {
    for (content, timed) in active(area.unwrap_or(&[]), local) {
        if let Content::Ids(list) = content {
            dated(rows, timed.header(), &timed_ids(timed.clock, list));
        }
    }
}

pub(super) fn rows(catalog: &Tables, (now, local): (Now, Now), collabs: &[CollabRun], spans: &Spans, file: &Areas) -> String {
    let endless = calendar::stamp(now.day + ENDLESS);
    let view = Run { start: now.day - 1, end: now.day + HORIZON };
    let mut rows = String::new();

    let events = kept(file.events.as_deref(), local);
    for tail in catalog.recurring.iter().filter(|tail| events || tail.rsplit('\t').next() == Some(CLUB_SALE)) {
        let _ = writeln!(rows, "20200101\t0\t{endless}\t{SWITCH}\t{tail}");
    }

    if events {
        for bundle in &catalog.bundles {
            for window in occurrences(bundle, spans, view) {
                dated(&mut rows, window, bundle.tail);
            }
        }

        for row in season_rows().iter().filter(|row| !row.ids.is_empty()) {
            for run in row.runs(spans, view) {
                dated(&mut rows, span(run), &ids(&row.ids));
            }
        }

        for (window, tail) in random_events(catalog, view) {
            dated(&mut rows, window, tail);
        }
    }
    listed(&mut rows, file.events.as_deref(), local);

    if kept(file.missions.as_deref(), local) {
        for tail in &catalog.missions {
            let _ = writeln!(rows, "20200101\t0\t{endless}\t{SWITCH}\t{tail}");
        }
        for (window, tail) in random_missions(catalog, view) {
            dated(&mut rows, window, tail);
        }
    }
    listed(&mut rows, file.missions.as_deref(), local);

    if kept(file.bonuses.as_deref(), local) {
        for day in (view.start..view.end).filter(|day| (day + 4).rem_euclid(7) == WEDNESDAY) {
            perk_rows(&mut rows, catalog, (span(Run { start: day, end: day + 1 }), None), Perk::Meownesday, &[]);
        }
        for (window, perk) in random_perks(view) {
            perk_rows(&mut rows, catalog, (window, None), perk, &[]);
        }
    }
    for (content, timed) in active(file.bonuses.as_deref().unwrap_or(&[]), local) {
        if let Content::Bonus { perk, maps } = content {
            perk_rows(&mut rows, catalog, (timed.header(), timed.clock), *perk, maps);
        }
    }

    for collab in collabs.iter().filter(|collab| collab.run.start < view.end && view.start < collab.run.end) {
        let window = Window { start: collab.run.start, start_time: SWITCH, end: collab.run.end, end_time: SWITCH };
        for bundle in catalog.bundles.iter().filter(|bundle| bundle.kind == Kind::Collab(collab.name)) {
            dated(&mut rows, window, bundle.tail);
        }
        for maps in catalog.collabs.iter().filter(|maps| maps.name == collab.name) {
            if !maps.steady.is_empty() {
                dated(&mut rows, window, &ids(&maps.steady));
            }
            rotation(&mut rows, now, collab.run, &maps.rotate);
        }
    }

    wrap(rows)
}

fn perk_rows(rows: &mut String, catalog: &Tables, (window, clock): (Window, Option<Clock>), perk: Perk, maps: &[i32]) {
    let marker = match perk {
        Perk::Meownesday => {
            for list in &catalog.meownesday {
                dated(rows, window, &timed_ids(clock, list));
            }
            return;
        }
        Perk::Energy => HALF_ENERGY,
        Perk::Xp => HALF_XP,
        Perk::Treasure => TREASURE,
    };
    let defaults = catalog.meownesday.iter().find_map(|list| list.split_first().filter(|(first, _)| **first == marker).map(|(_, rest)| rest)).unwrap_or(&[]);
    let mut list = vec![marker];
    list.extend_from_slice(if maps.is_empty() { defaults } else { maps });
    dated(rows, window, &timed_ids(clock, &list));
}

fn rotation(rows: &mut String, now: Now, run: Run, maps: &[u32]) {
    if maps.is_empty() {
        return;
    }

    let switch = i64::from(SWITCH / 100) * 60 + i64::from(SWITCH % 100);
    let first = run.start * 1440 + switch;
    let last = run.end * 1440 + switch;
    let from = (now.day - 1) * 1440;
    let to = (now.day + 2) * 1440;
    let mut turn = 0;
    let mut start = first;

    while start < last {
        let end = (start + ROTATE_MINUTES).min(last);
        if start < to && from < end {
            let window = Window { start: start.div_euclid(1440), start_time: clock(start), end: end.div_euclid(1440), end_time: clock(end) };
            dated(rows, window, &ids(&[maps[turn % maps.len()]]));
        }
        start = end;
        turn += 1;
    }
}

fn clock(minutes: i64) -> u32 {
    let of_day = minutes.rem_euclid(1440);
    (of_day / 60 * 100 + of_day % 60) as u32
}

fn occurrences(bundle: &Bundle, spans: &Spans, view: Run) -> Vec<Window> {
    let Some(first) = bundle.windows.first().copied() else {
        return Vec::new();
    };

    let candidates: Vec<Window> = match bundle.kind {
        Kind::Season(RAINY) => spans.runs(RAINY, view).into_iter().map(span).collect(),
        Kind::Season(name) if !spans.holds(name) => Vec::new(),
        Kind::Yearly | Kind::Season(_) => {
            let year = calendar::year(view.start);
            bundle.windows.iter().flat_map(|window| (year - 1..=year + 1).map(move |target| shifted(*window, target))).collect()
        }
        Kind::Periodic => {
            let period = bundle.windows.get(1).map_or(PERIOD_DEFAULT, |second| ((second.start - first.start) / 7 * 7).max(28));
            let k_from = (view.start - first.end).div_euclid(period);
            let k_to = (view.end - first.start).div_euclid(period) + 1;
            (k_from..=k_to)
                .map(|k| Window { start: first.start + k * period, end: first.end + k * period, ..first })
                .collect()
        }
        _ => Vec::new(),
    };

    candidates.into_iter().filter(|window| window.start < view.end && view.start < window.end).collect()
}

fn shifted(window: Window, target: i64) -> Window {
    let offset = target - calendar::year(window.start);
    let move_by = |day: i64| {
        let (year, month, date) = calendar::civil_from_days(day);
        calendar::days_from_civil(year + offset, month, if month == 2 { date.min(28) } else { date })
    };

    Window { start: move_by(window.start), end: move_by(window.end), ..window }
}

fn choose(stream: &mut Stream, open: &[usize], last_seen: &[i64], day: i64) -> Option<usize> {
    let random = *open.get(stream.below(open.len()))?;
    let oldest = open.iter().copied().min_by_key(|&index| last_seen[index]).unwrap_or(random);

    Some(if day - last_seen[oldest] >= EVENT_DROUGHT { oldest } else { random })
}

fn length_of(bundle: &Bundle) -> i64 {
    bundle.windows.first().map_or(EVENT_DAYS, |window| (window.end - window.start).clamp(3, 14))
}

fn random_events(catalog: &Tables, view: Run) -> Vec<(Window, &'static str)> {
    let pool: Vec<&Bundle> = catalog.bundles.iter().filter(|bundle| bundle.kind == Kind::Event).collect();
    let mut stream = Stream::new("events");
    let mut last_seen = vec![EPOCH; pool.len()];
    let mut running: Vec<(usize, i64)> = Vec::new();
    let mut wanted = EVENT_LEAST + stream.below(EVENT_SPREAD);
    let mut out = Vec::new();

    for day in EPOCH..view.end {
        let before = running.len();
        running.retain(|(_, end)| *end > day);
        if running.len() < before {
            wanted = EVENT_LEAST + stream.below(EVENT_SPREAD);
        }

        while running.len() < wanted.min(pool.len()) {
            let open: Vec<usize> = (0..pool.len()).filter(|index| !running.iter().any(|(busy, _)| busy == index)).collect();
            let Some(index) = choose(&mut stream, &open, &last_seen, day) else {
                break;
            };
            last_seen[index] = day;
            let window = Window { start: day, start_time: SWITCH, end: day + length_of(pool[index]), end_time: SWITCH };
            running.push((index, window.end));
            if window.start < view.end && view.start < window.end {
                out.push((window, pool[index].tail));
            }
        }
    }

    out
}

fn random_missions(catalog: &Tables, view: Run) -> Vec<(Window, &'static str)> {
    let pool: Vec<&Bundle> = catalog.bundles.iter().filter(|bundle| bundle.kind == Kind::Mission).collect();
    let open: Vec<usize> = (0..pool.len()).collect();
    let mut stream = Stream::new("missions");
    let mut last_seen = vec![EPOCH; pool.len()];
    let mut busy_until = EPOCH;
    let mut out = Vec::new();

    for day in EPOCH..view.end {
        if day < busy_until || stream.below(MISSION_ODDS) != 0 {
            continue;
        }
        let Some(index) = choose(&mut stream, &open, &last_seen, day) else {
            break;
        };
        last_seen[index] = day;
        let window = Window { start: day, start_time: SWITCH, end: day + length_of(pool[index]), end_time: SWITCH };
        busy_until = window.end;
        if window.start < view.end && view.start < window.end {
            out.push((window, pool[index].tail));
        }
    }

    out
}

fn random_perks(view: Run) -> Vec<(Window, Perk)> {
    let mut out = Vec::new();

    for (perk, name, odds, lengths) in PERKS {
        let mut stream = Stream::new(name);
        let mut busy_until = EPOCH;

        for day in EPOCH..view.end {
            if day < busy_until || stream.below(odds) != 0 {
                continue;
            }
            let window = Window { start: day, start_time: SWITCH, end: day + lengths[stream.below(lengths.len())], end_time: SWITCH };
            busy_until = window.end;
            if window.start < view.end && view.start < window.end {
                out.push((window, perk));
            }
        }
    }

    out
}
