use std::fmt::Write;

use crate::common::{calendar::{self, EPOCH, Now, SWITCH}, overrides::{Areas, Content, Drawing, Entry, STARTER_SLOTS}, random::Stream};

use super::{
    Clock, ENDLESS, FIRST, LOOKAHEAD, Run, Timed, VERSION, active,
    catalog::{Kind, Tables, Window},
    collabs::{CollabRun, collab_at},
    dated, kept,
    seasons::Spans,
    subs, wrap,
};

const GATE: &str = "999999\t999999\t0";
const NO_GACHA: &str = "This mod does not support the gacha system.";
const STARTER_TYPE_FIELD: usize = 4;
const STARTER_SINGLE: &str = "2";
const STARTER_ELEVEN: &str = "3";
const STARTER_COUNT_FIELD: usize = 5;
const STARTER_ENTRY: usize = 15;
const STARTER_PRICE: usize = 1;
const SLOTS: usize = 4;
const LEGEND_SLOT: usize = 4;
const PLATINUM_SLOT: usize = 5;
const RARE: u32 = 1;
const CAPSULE: u32 = 4;
const PRICE: u32 = 150;
const PLAIN_FLAGS: u32 = 0x4000;
const GUARANTEED_FLAGS: u32 = 0x1078;
const STEP_UP_FLAGS: u32 = 4;
const UBER: usize = 3;
const BASE_DAYS: i64 = 3;
const SPECIAL_DAYS: i64 = 7;
const BASE_DROUGHT: i64 = 60;
const SPECIAL_DROUGHT: i64 = 150;
const COLLAB_GUARANTEED: i64 = 7;

#[derive(Clone, Copy, PartialEq)]
enum Draw {
    Plain,
    Guaranteed,
    StepUp,
    GuaranteedFrom(i64),
}

impl Draw {
    fn roll(stream: &mut Stream) -> Self {
        match stream.below(100) {
            0..8 => Self::Guaranteed,
            8..12 => Self::StepUp,
            _ => Self::Plain,
        }
    }

    fn chosen(drawing: Drawing, run: Run) -> Self {
        match drawing {
            Drawing::Plain => Self::Plain,
            Drawing::Guaranteed => Self::Guaranteed,
            Drawing::StepUp => Self::StepUp,
            Drawing::GuaranteedLast(days) => Self::GuaranteedFrom((run.end - days).max(run.start)),
        }
    }

    fn flags(self) -> u32 {
        match self {
            Self::Plain | Self::GuaranteedFrom(_) => PLAIN_FLAGS,
            Self::Guaranteed => GUARANTEED_FLAGS,
            Self::StepUp => STEP_UP_FLAGS,
        }
    }
}

#[derive(Clone, Copy)]
struct Shown {
    set: u32,
    rates: [u32; 5],
    run: Run,
    draw: Draw,
}

fn file_slots(local: Now, entries: &[Entry]) -> Vec<(usize, Shown, &str, Option<Clock<'_>>)> {
    active(entries, local)
        .filter_map(|(content, timed)| match content {
            Content::Banner { slot, set, rates, text, draw } => Some((*slot, Shown { set: *set, rates: *rates, run: timed.run, draw: Draw::chosen(*draw, timed.run) }, text.as_str(), timed.clock)),
            _ => None,
        })
        .collect()
}

fn overrides(catalog: &Tables, collabs: &[CollabRun], spans: &Spans, day: i64) -> Vec<Shown> {
    let collab = collab_at(collabs, day);
    let mut shown: Vec<Shown> = catalog
        .banners
        .iter()
        .filter_map(|banner| match (banner.kind, collab) {
            (Kind::Collab(name), Some(active)) if name == active.name => Some(Shown { set: banner.set, rates: banner.rates, run: active.run, draw: Draw::GuaranteedFrom(active.run.end - COLLAB_GUARANTEED) }),
            _ => None,
        })
        .collect();

    shown.extend(catalog.banners.iter().filter_map(|banner| match banner.kind {
        Kind::Season(name) => spans.run(name, day).map(|run| Shown { set: banner.set, rates: banner.rates, run, draw: Draw::Plain }),
        _ => None,
    }));

    shown.truncate(SLOTS);
    shown
}

fn slots(catalog: &Tables, now: Now, collabs: &[CollabRun], spans: &Spans, fests: bool) -> Vec<Shown> {
    let banners = &catalog.banners;
    let mut stream = Stream::new("banner");
    let mut events = Stream::new("banner event");
    let mut last_seen = vec![EPOCH; banners.len()];
    let mut running: [Option<(usize, Shown)>; SLOTS] = [None; SLOTS];
    let mut today: Vec<(Shown, bool)> = Vec::new();
    let mut ahead: Vec<usize> = Vec::new();

    for day in EPOCH..=now.day + LOOKAHEAD {
        let over = overrides(catalog, collabs, spans, day);
        let free = SLOTS - over.len();

        for slot in 0..SLOTS {
            if slot >= free {
                running[slot] = None;
                continue;
            }
            if running[slot].is_none_or(|(_, shown)| shown.run.end <= day) && day <= now.day {
                let busy: Vec<usize> = running.iter().flatten().map(|(index, _)| *index).collect();
                let index = pick(catalog, &mut stream, day, &last_seen, (&busy, fests));
                let banner = &banners[index];
                let length = if banner.kind == Kind::Base { BASE_DAYS } else { SPECIAL_DAYS };
                let set = match banner.alternate {
                    Some(alternate) if stream.below(2) == 1 => alternate,
                    _ => banner.set,
                };
                let draw = if banner.kind == Kind::Base { Draw::roll(&mut events) } else { Draw::Plain };
                last_seen[index] = day;
                running[slot] = Some((index, Shown { set, rates: banner.rates, run: Run { start: day, end: day + length }, draw }));
            }
        }

        if day == now.day {
            today = (0..SLOTS)
                .filter_map(|slot| match running[slot] {
                    Some((_, shown)) if slot < free => Some((shown, true)),
                    _ => over.get(SLOTS - 1 - slot).map(|&shown| (shown, false)),
                })
                .collect();
        }
        if day > now.day {
            ahead.push(free);
        }
    }

    for (slot, (shown, regular)) in today.iter_mut().enumerate() {
        if let Some(offset) = ahead.iter().position(|&free| slot >= free)
            && *regular
        {
            shown.run.end = shown.run.end.min(now.day + 1 + offset as i64);
        }
    }

    today.into_iter().map(|(shown, _)| shown).collect()
}

fn pick(catalog: &Tables, stream: &mut Stream, day: i64, last_seen: &[i64], (busy, fests): (&[usize], bool)) -> usize {
    let roll = stream.below(100);
    let wanted = match roll {
        0..85 => Kind::Base,
        85..95 => Kind::Event,
        _ if fests => Kind::Fest,
        _ => Kind::Base,
    };
    let candidates = |kind: Kind| -> Vec<usize> { (0..catalog.banners.len()).filter(|index| catalog.banners[*index].kind == kind && !busy.contains(index)).collect() };
    let mut pool = candidates(wanted);
    let drought = if wanted == Kind::Base { BASE_DROUGHT } else { SPECIAL_DROUGHT };

    if pool.is_empty() {
        pool = candidates(Kind::Base);
    }

    let random = pool.get(stream.below(pool.len())).copied().unwrap_or(0);
    let oldest = pool.iter().copied().min_by_key(|&index| last_seen[index]);

    match oldest {
        Some(oldest) if day - last_seen[oldest] >= drought => oldest,
        _ => random,
    }
}

pub(super) fn rows(catalog: &Tables, (now, local): (Now, Now), collabs: &[CollabRun], spans: &Spans, (file, fests): (&Areas, bool)) -> String {
    let mut rows = String::new();
    let entries = file.banners.as_deref().unwrap_or(&[]);
    let default = kept(file.banners.as_deref(), local);

    let normal: Vec<Timed> = if default {
        Vec::new()
    } else {
        let running: Vec<Timed> = active(entries, local).filter(|(content, _)| matches!(content, Content::Normal)).map(|(_, timed)| timed).collect();
        let longest = running.iter().filter(|timed| timed.clock.is_none()).max_by_key(|timed| timed.run.end).copied();
        longest.into_iter().chain(running.iter().filter(|timed| timed.clock.is_some()).copied()).collect()
    };
    let starters = starter_slots(file);
    for tail in catalog.gatya.iter().filter(|tail| default || starter_special(tail)) {
        let shaped = starter_special(tail).then(|| starter_row(tail, starters)).flatten();
        dated(&mut rows, Window { start: FIRST, start_time: 0, end: now.day + ENDLESS, end_time: SWITCH }, shaped.as_deref().unwrap_or(tail));
    }
    for timed in normal {
        for tail in catalog.gatya.iter().filter(|tail| !starter_special(tail)).filter_map(|tail| retimed(tail, timed.clock)) {
            dated(&mut rows, timed.header(), &tail);
        }
    }

    if default {
        let forever = Run { start: FIRST, end: now.day + ENDLESS };
        for banner in catalog.banners.iter().filter(|banner| banner.kind == Kind::Permanent) {
            let slot = if banner.rates[4] > 0 { LEGEND_SLOT } else { PLATINUM_SLOT };
            gatya_row(&mut rows, Row { kind: RARE, slot, shown: Shown { set: banner.set, rates: banner.rates, run: forever, draw: Draw::Plain }, price: 0, version: VERSION, message: "", clock: None });
        }
        for (slot, shown) in slots(catalog, now, collabs, spans, fests).into_iter().enumerate() {
            gatya_row(&mut rows, Row { kind: RARE, slot, shown, price: PRICE, version: VERSION, message: "", clock: None });
        }
    }

    for (slot, shown, message, clock) in file_slots(local, entries) {
        gatya_row(&mut rows, Row { kind: RARE, slot, shown, price: PRICE, version: VERSION, message, clock });
    }

    for (content, Timed { run, clock }) in active(entries, local) {
        match content {
            Content::NoGacha { text } => gatya_row(&mut rows, Row { kind: RARE, slot: 0, shown: Shown { set: 0, rates: [0, 10_000, 0, 0, 0], run, draw: Draw::Plain }, price: PRICE, version: GATE, message: if text.is_empty() { NO_GACHA } else { text }, clock }),
            Content::Capsule { position, set, rates } => gatya_row(&mut rows, Row { kind: CAPSULE, slot: *position, shown: Shown { set: *set, rates: *rates, run, draw: Draw::Plain }, price: 0, version: VERSION, message: "", clock }),
            _ => {}
        }
    }

    let collab = collab_at(collabs, now.day);
    let mut position = active(entries, local)
        .filter_map(|(content, _)| match content {
            Content::Capsule { position, .. } => Some(position + 1),
            _ => None,
        })
        .max()
        .unwrap_or(0);
    for capsule in catalog.capsules.iter().filter(|_| default) {
        let run = match capsule.kind {
            Kind::Season(name) => spans.run(name, now.day),
            Kind::Collab(name) => collab.filter(|active| active.name == name).map(|active| active.run),
            _ => None,
        };
        if let Some(run) = run {
            for &set in &capsule.sets {
                gatya_row(&mut rows, Row { kind: CAPSULE, slot: position, shown: Shown { set, rates: capsule.rates, run, draw: Draw::Plain }, price: 0, version: VERSION, message: "", clock: None });
                position += 1;
            }
        }
    }

    wrap(rows)
}

struct Row<'a> {
    kind: u32,
    slot: usize,
    shown: Shown,
    price: u32,
    version: &'static str,
    message: &'a str,
    clock: Option<Clock<'a>>,
}

fn gatya_row(rows: &mut String, row: Row) {
    let texts = if row.kind == CAPSULE { "\t\t" } else { "" };
    let window = Timed { run: row.shown.run, clock: row.clock }.header();
    let _ = write!(rows, "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", calendar::stamp(window.start), window.start_time, calendar::stamp(window.end), window.end_time, row.version, subs(row.clock), row.kind, row.slot + 1);

    for _ in 0..row.slot {
        let _ = write!(rows, "\t-1{}\t{texts}", "\t0".repeat(13));
    }

    let _ = write!(rows, "\t{}\t{}\t0\t{}", row.shown.set, row.price, row.shown.draw.flags());
    for (tier, rate) in row.shown.rates.into_iter().enumerate() {
        let guaranteed = u32::from(tier == UBER && row.shown.draw == Draw::Guaranteed);
        let _ = write!(rows, "\t{rate}\t{guaranteed}");
    }
    let _ = writeln!(rows, "\t{}{texts}", row.message);

    if let Draw::GuaranteedFrom(turn) = row.shown.draw {
        gatya_row(rows, Row { shown: Shown { run: Run { start: turn, ..row.shown.run }, draw: Draw::Guaranteed, ..row.shown }, ..row });
    }
}

fn starter_special(tail: &str) -> bool {
    matches!(tail.split('\t').nth(STARTER_TYPE_FIELD), Some(STARTER_SINGLE | STARTER_ELEVEN))
}

fn starter_slots(file: &Areas) -> u8 {
    file.bonuses
        .iter()
        .flatten()
        .filter_map(|entry| match entry.content {
            Content::Special { slots } => Some(slots),
            Content::Default => Some(STARTER_SLOTS),
            _ => None,
        })
        .reduce(|union, slots| union | slots)
        .unwrap_or(STARTER_SLOTS)
}

fn starter_row(tail: &str, slots: u8) -> Option<String> {
    let fields: Vec<&str> = tail.split('\t').collect();
    let head = fields.get(..STARTER_COUNT_FIELD)?;
    let template = fields.get(STARTER_COUNT_FIELD + 1..STARTER_COUNT_FIELD + 1 + STARTER_ENTRY)?;
    let count = u8::BITS - slots.leading_zeros();

    let mut row = format!("{}\t{count}", head.join("\t"));
    for slot in 0..count {
        let priced = slots & (1 << slot) != 0;
        for (index, field) in template.iter().enumerate() {
            let field = if index == STARTER_PRICE && !priced { "0" } else { field };
            let _ = write!(row, "\t{field}");
        }
    }
    (count > 0).then_some(row)
}

fn retimed(tail: &str, clock: Option<Clock>) -> Option<String> {
    let fields: Vec<&str> = tail.splitn(5, '\t').collect();
    match (clock, fields.as_slice()) {
        (None, _) => Some(tail.to_owned()),
        (Some(clock), [low, high, platform, "0", rest]) => Some(format!("{low}\t{high}\t{platform}\t1\t{clock}\t{rest}")),
        (Some(_), _) => None,
    }
}
