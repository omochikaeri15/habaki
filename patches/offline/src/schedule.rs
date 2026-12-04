use std::{
    collections::VecDeque,
    fmt::{self, Display, Formatter, Write},
};

use super::{
    calendar::{self, EPOCH, Now, SWITCH},
    catalog::{Bundle, Catalog, Kind, Window, catalog},
    overrides::{Content, Entry, Overrides, Perk},
    random::Stream,
};

const VERSION: &str = "150700\t999999\t0";
const GATE: &str = "999999\t999999\t0";
const NO_GACHA: &str = "This mod does not support the gacha system.";
const FIRST: i64 = calendar::day_of_stamp(20_200_101);
const DAILY: u32 = 1;
const LOGIN_EVENTS: u32 = 100_000;
const STAMPS: &str = "Login Stamps";
const STAMPS_TEXT: &str = "Log in each day for a new stamp";
const PROGRESS: (u32, u32) = (7, 0);
const MEOW_MEOW_DAY: u32 = 22;
const RARE_TICKET: u32 = 203;
const LEADERSHIP: u32 = 220;
const TICKET: Gift = Gift { event: 2, days: Days::Every, item: 202, amount: 1, title: "Daily Cat Ticket", text: "Get one free Cat Ticket every day!", progress: PROGRESS, bound: None };
const CLUB: Gift = Gift { event: 5100, days: Days::Every, item: 930, amount: 0, title: "Officers' Club Stamps", text: "Members get 30 Cat Food each day, up to 600", progress: PROGRESS, bound: None };
const GIFTS: [Gift; 7] = [
    Gift { event: 2382, days: Days::Monthly(MEOW_MEOW_DAY), item: RARE_TICKET, amount: 1, title: "Meow Meow Day", text: "A free Rare Ticket every 22nd", progress: PROGRESS, bound: None },
    Gift { event: 2383, days: Days::Monthly(MEOW_MEOW_DAY), item: LEADERSHIP, amount: 1, title: "Meow Meow Day", text: "A free Leadership every 22nd", progress: PROGRESS, bound: None },
    Gift { event: 2502, days: Days::Weekly(1 << WEDNESDAY), item: LEADERSHIP, amount: 1, title: "Meow-nesday Gift", text: "A free Leadership every Wednesday", progress: (1, 0), bound: None },
    Gift { event: 51_177, days: Days::Every, item: 949, amount: 0, title: "Welcome Back", text: "A gift each day for coming back", progress: PROGRESS, bound: None },
    Gift { event: 52_198, days: Days::Every, item: 35_030, amount: 0, title: "Welcome Back Gift", text: "A little something for coming back", progress: (100, 0), bound: Some((1100, 2)) },
    Gift { event: 52_199, days: Days::Every, item: 35_031, amount: 0, title: "Welcome Back Gift", text: "A little something for coming back", progress: (1100, 0), bound: Some((1300, 2)) },
    Gift { event: 52_200, days: Days::Every, item: 35_032, amount: 0, title: "Welcome Back Gift", text: "A little something for coming back", progress: (1300, 0), bound: None },
];
const NAMES: &[(&str, &str)] = &[
    ("lunar-new-year", "Lunar New Year"),
    ("spring", "Spring"),
    ("easter", "Easter"),
    (RAINY, "Rainy Season"),
    ("june-bride", "June Bride"),
    ("summer", "Summer"),
    ("halloween", "Halloween"),
    ("christmas", "Christmas"),
    ("baki", "Baki"),
    ("betakkuma", "Betakkuma"),
    ("crash-fever", "Crash Fever"),
    ("demon-slayer", "Demon Slayer"),
    ("evangelion", "Evangelion"),
    ("fate-stay-night-heavens-feel", "Heaven's Feel"),
    ("hatsune-miku", "Hatsune Miku"),
    ("madoka-magica", "Madoka Magica"),
    ("mentiori", "Mentori"),
    ("merc-storia", "Merc Storia"),
    ("metal-slug", "Metal Slug"),
    ("neo-mushroom-garden", "Mushroom Garden"),
    ("pac-man", "PAC-MAN"),
    ("pikotaro", "Pikotaro"),
    ("power-pro-baseball", "Power Pro Baseball"),
    ("princess-punt", "Princess Punt"),
    ("ranma-1/2", "Ranma 1/2"),
    ("rurouni-kenshin", "Rurouni Kenshin"),
    ("shakurel", "Shakurel Planet"),
    ("shoumetsu-toshi", "Shoumetsu Toshi"),
    ("sonic", "Sonic"),
    ("street-fighter", "Street Fighter"),
    ("tower-of-saviors", "Tower of Saviors"),
    ("world-trigger", "World Trigger"),
];
const LOOKAHEAD: i64 = 30;
const HORIZON: i64 = 14;
const ENDLESS: i64 = 365;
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
const COLLAB_DAYS: i64 = 14;
const COLLAB_GUARANTEED: i64 = 7;
const COLLAB_EVERY: i64 = 7;
const COLLAB_START: usize = 400;
const COLLAB_STEP: usize = 200;
const COLLAB_REST: usize = 5;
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
const HALF_ENERGY: i32 = 112;
const TREASURE: i32 = 102;
const WEDNESDAY: i64 = 3;
const PERKS: [(Perk, &str, usize, &[i64]); 3] = [(Perk::Energy, "half energy", PERK_ODDS, &PERK_LENGTHS), (Perk::Xp, "half xp", XP_ODDS, &XP_LENGTHS), (Perk::Treasure, "treasure", PERK_ODDS, &PERK_LENGTHS)];
const PERIOD_DEFAULT: i64 = 120;
const ROTATE_MINUTES: i64 = 240;
const RAINY: &str = "rainy-season";
const SEASONS: &[(&str, u32, u32)] = &[
    ("lunar-new-year", 125, 215),
    ("spring", 310, 331),
    ("easter", 401, 420),
    (RAINY, 527, 610),
    ("june-bride", 701, 721),
    ("summer", 801, 915),
    ("halloween", 1020, 1115),
    ("christmas", 1201, 1226),
];

pub(crate) struct Files {
    pub(crate) sale: String,
    pub(crate) gatya: String,
}

#[derive(Clone, Copy)]
pub(crate) struct Boosts {
    pub(crate) ticket: bool,
    pub(crate) club: bool,
}

#[derive(Clone, Copy)]
enum Days {
    Every,
    Monthly(u32),
    Weekly(u32),
}

impl Display for Days {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Every => write!(formatter, "0"),
            Self::Monthly(day) => write!(formatter, "1\t0\t1\t{day}\t0\t0"),
            Self::Weekly(mask) => write!(formatter, "1\t0\t0\t{mask}\t0"),
        }
    }
}

struct Gift<'a> {
    event: u32,
    days: Days,
    item: u32,
    amount: u32,
    title: &'a str,
    text: &'a str,
    progress: (u32, u32),
    bound: Option<(u32, u32)>,
}

#[derive(Clone, Copy)]
struct Run {
    start: i64,
    end: i64,
}

struct CollabRun {
    run: Run,
    name: &'static str,
}

struct Spans(Vec<(&'static str, u32, u32)>);

#[derive(Clone, Copy, PartialEq)]
enum Draw {
    Plain,
    Guaranteed,
    StepUp,
}

impl Draw {
    fn roll(stream: &mut Stream) -> Self {
        match stream.below(100) {
            0..8 => Self::Guaranteed,
            8..12 => Self::StepUp,
            _ => Self::Plain,
        }
    }

    fn flags(self) -> u32 {
        match self {
            Self::Plain => PLAIN_FLAGS,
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

pub(crate) fn generate(now: Now, overrides: &Overrides) -> Files {
    let now = game_day(now);
    let catalog = catalog();
    let collabs = collabs(catalog, now, overrides);
    let spans = season_spans(catalog);

    Files { sale: sale(catalog, now, &collabs, &spans, overrides), gatya: gatya(catalog, now, &collabs, &spans, overrides) }
}

pub(crate) fn items(now: Now, overrides: &Overrides, boosts: Boosts) -> String {
    let now = game_day(now);
    let catalog = catalog();
    let always = Window { start: FIRST, start_time: 0, end: now.day + ENDLESS, end_time: 0 };
    let mut rows = String::new();

    let fixed = [boosts.ticket.then_some(&TICKET), boosts.club.then_some(&CLUB)];
    for gift in fixed.into_iter().flatten().chain(&GIFTS) {
        item_row(&mut rows, always, gift);
    }

    for (id, run) in logins(catalog, now, &collabs(catalog, now, overrides), &season_spans(catalog), overrides) {
        let title = catalog.logins.iter().find(|login| login.id == id).and_then(|login| display_name(login.kind)).map_or_else(|| STAMPS.to_owned(), |name| format!("{name} {STAMPS}"));
        item_row(&mut rows, span(run), &Gift { event: LOGIN_EVENTS + id, days: Days::Every, item: id, amount: 0, title: &title, text: STAMPS_TEXT, progress: PROGRESS, bound: None });
    }

    wrap(rows)
}

fn game_day(now: Now) -> Now {
    Now { day: if now.hhmm < SWITCH { now.day - 1 } else { now.day }, ..now }
}

fn collabs(catalog: &Catalog, now: Now, overrides: &Overrides) -> Vec<CollabRun> {
    if overrides.banners.is_some() || overrides.events.is_some() { Vec::new() } else { collab_runs(&collab_names(catalog), now.day + LOOKAHEAD) }
}

fn logins(catalog: &Catalog, now: Now, collabs: &[CollabRun], spans: &Spans, file: &Overrides) -> Vec<(u32, Run)> {
    let collab = collab_at(collabs, now.day);
    let mut running: Vec<(u32, Run)> = Vec::new();

    match &file.logins {
        Some(entries) => {
            for (content, run) in active(entries, now.day) {
                if let Content::Login(id) = content
                    && !running.iter().any(|(taken, _)| taken == id)
                {
                    running.push((*id, run));
                }
            }
        }
        None => {
            for login in &catalog.logins {
                let run = match login.kind {
                    Kind::Season(name) => spans.run(name, now.day),
                    Kind::Collab(name) => collab.filter(|active| active.name == name).map(|active| active.run),
                    _ => None,
                };
                if let Some(run) = run {
                    running.push((login.id, run));
                }
            }
        }
    }

    running
}

fn display_name(kind: Kind) -> Option<&'static str> {
    let (Kind::Season(label) | Kind::Collab(label)) = kind else {
        return None;
    };
    NAMES.iter().find(|(key, _)| *key == label).map(|(_, name)| *name)
}

fn item_row(rows: &mut String, window: Window, gift: &Gift) {
    let bound = gift.bound.map_or_else(String::new, |(value, mode)| format!("\t0\t0\t{value}\t{mode}"));
    let (progress, mode) = gift.progress;
    dated(rows, window, &format!("{VERSION}\t{}\t{}\t{}\t{}\t{}\t{}\t{progress}\t{mode}\t{DAILY}{bound}", gift.days, gift.event, gift.item, gift.amount, gift.title, gift.text));
}

fn active(entries: &[Entry], day: i64) -> impl Iterator<Item = (&Content, Run)> {
    entries.iter().filter_map(move |entry| entry.when.run(day).map(|(start, end)| (&entry.content, Run { start, end })))
}

fn file_slots<'a>(catalog: &Catalog, now: Now, collabs: &[CollabRun], spans: &Spans, entries: &'a [Entry]) -> Vec<(usize, Shown, &'a str)> {
    let mut chosen: Vec<(usize, Shown, &str)> = active(entries, now.day)
        .filter_map(|(content, run)| match content {
            Content::Banner { slot, set, rates, text } => Some((*slot, Shown { set: *set, rates: *rates, run, draw: Draw::Plain }, text.as_str())),
            _ => None,
        })
        .collect();

    let mut seasonal = overrides(catalog, collabs, spans, now.day).into_iter();
    for slot in (0..SLOTS).rev() {
        if !chosen.iter().any(|(taken, ..)| *taken == slot)
            && let Some(shown) = seasonal.next()
        {
            chosen.push((slot, shown, ""));
        }
    }

    chosen
}

fn wrap(rows: String) -> String {
    format!("[start]\n{rows}[end]")
}

fn collab_names(catalog: &Catalog) -> Vec<&'static str> {
    let mut names: Vec<&'static str> = catalog
        .banners
        .iter()
        .map(|banner| banner.kind)
        .chain(catalog.capsules.iter().map(|capsule| capsule.kind))
        .chain(catalog.logins.iter().map(|login| login.kind))
        .chain(catalog.bundles.iter().map(|bundle| bundle.kind))
        .filter_map(|kind| match kind {
            Kind::Collab(name) => Some(name),
            _ => None,
        })
        .chain(catalog.collabs.iter().map(|collab| collab.name))
        .collect();

    names.sort_unstable();
    names.dedup();
    names
}

fn collab_runs(names: &[&'static str], until: i64) -> Vec<CollabRun> {
    let mut stream = Stream::new("collab");
    let mut chance = COLLAB_START;
    let mut recent: VecDeque<&'static str> = VecDeque::new();
    let mut runs: Vec<CollabRun> = Vec::new();
    let mut day = EPOCH;

    while day <= until {
        if runs.last().is_none_or(|last| day >= last.run.end) {
            if stream.below(10_000) < chance {
                let eligible: Vec<&'static str> = names.iter().copied().filter(|name| !recent.contains(name)).collect();
                if let Some(&name) = eligible.get(stream.below(eligible.len())) {
                    runs.push(CollabRun { run: Run { start: day, end: day + COLLAB_DAYS }, name });
                    recent.push_back(name);
                    if recent.len() > COLLAB_REST {
                        recent.pop_front();
                    }
                }
                chance = COLLAB_START;
            } else {
                chance += COLLAB_STEP;
            }
        }
        day += COLLAB_EVERY;
    }

    runs
}

fn collab_at(collabs: &[CollabRun], day: i64) -> Option<&CollabRun> {
    collabs.iter().find(|collab| collab.run.start <= day && day < collab.run.end)
}

fn season_spans(catalog: &Catalog) -> Spans {
    let mut spans: Vec<(&'static str, u32, u32)> = SEASONS.to_vec();

    for bundle in &catalog.bundles {
        if let Kind::Season(name) = bundle.kind
            && name != RAINY
        {
            let start = bundle.windows.iter().map(|window| calendar::month_day(window.start)).min();
            let end = bundle.windows.iter().map(|window| calendar::month_day(window.end)).max();
            if let (Some(start), Some(end)) = (start, end) {
                match spans.iter_mut().find(|(season, _, _)| *season == name) {
                    Some(span) => *span = (name, span.1.min(start), span.2.max(end)),
                    None => spans.push((name, start, end)),
                }
            }
        }
    }

    Spans(spans)
}

impl Spans {
    fn run(&self, name: &str, day: i64) -> Option<Run> {
        let &(_, start, end) = self.0.iter().find(|(season, _, _)| *season == name)?;
        let year = calendar::year(day);

        [year - 1, year].into_iter().find_map(|first| {
            let from = calendar::days_from_civil(first, start / 100, start % 100);
            let to_year = if end < start { first + 1 } else { first };
            let to = calendar::days_from_civil(to_year, end / 100, end % 100) + 1;
            (from <= day && day < to).then_some(Run { start: from, end: to })
        })
    }
}

fn overrides(catalog: &Catalog, collabs: &[CollabRun], spans: &Spans, day: i64) -> Vec<Shown> {
    let collab = collab_at(collabs, day);
    let mut shown: Vec<Shown> = catalog
        .banners
        .iter()
        .filter_map(|banner| match (banner.kind, collab) {
            (Kind::Collab(name), Some(active)) if name == active.name => {
                let turn = active.run.end - COLLAB_GUARANTEED;
                let (run, draw) = if day < turn { (Run { start: active.run.start, end: turn }, Draw::Plain) } else { (Run { start: turn, end: active.run.end }, Draw::Guaranteed) };
                Some(Shown { set: banner.set, rates: banner.rates, run, draw })
            }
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

fn slots(catalog: &Catalog, now: Now, collabs: &[CollabRun], spans: &Spans) -> Vec<Shown> {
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
                let index = pick(catalog, &mut stream, day, &last_seen, &busy);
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

fn pick(catalog: &Catalog, stream: &mut Stream, day: i64, last_seen: &[i64], busy: &[usize]) -> usize {
    let roll = stream.below(100);
    let wanted = match roll {
        0..85 => Kind::Base,
        85..95 => Kind::Event,
        _ => Kind::Fest,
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

fn gatya(catalog: &Catalog, now: Now, collabs: &[CollabRun], spans: &Spans, file: &Overrides) -> String {
    let mut rows = String::new();

    let normal = match &file.banners {
        Some(entries) => active(entries, now.day).filter(|(content, _)| matches!(content, Content::Normal)).map(|(_, run)| run).max_by_key(|run| run.end).map(span),
        None => Some(Window { start: FIRST, start_time: 0, end: now.day + ENDLESS, end_time: SWITCH }),
    };
    if let Some(window) = normal {
        for tail in &catalog.gatya {
            dated(&mut rows, window, tail);
        }
    }

    if file.banners.is_none() {
        let forever = Run { start: FIRST, end: now.day + ENDLESS };
        for banner in catalog.banners.iter().filter(|banner| banner.kind == Kind::Permanent) {
            let slot = if banner.rates[4] > 0 { LEGEND_SLOT } else { PLATINUM_SLOT };
            gatya_row(&mut rows, Row { kind: RARE, slot, shown: Shown { set: banner.set, rates: banner.rates, run: forever, draw: Draw::Plain }, price: 0, version: VERSION, message: "" });
        }
    }

    let running = match &file.banners {
        Some(entries) => file_slots(catalog, now, collabs, spans, entries),
        None => slots(catalog, now, collabs, spans).into_iter().enumerate().map(|(slot, shown)| (slot, shown, "")).collect(),
    };
    for (slot, shown, message) in running {
        gatya_row(&mut rows, Row { kind: RARE, slot, shown, price: PRICE, version: VERSION, message });
    }

    if let Some(entries) = &file.banners {
        for (content, run) in active(entries, now.day) {
            match content {
                Content::NoGacha { text } => gatya_row(&mut rows, Row { kind: RARE, slot: 0, shown: Shown { set: 0, rates: [0, 10_000, 0, 0, 0], run, draw: Draw::Plain }, price: PRICE, version: GATE, message: if text.is_empty() { NO_GACHA } else { text } }),
                Content::Capsule { position, set, rates } => gatya_row(&mut rows, Row { kind: CAPSULE, slot: *position, shown: Shown { set: *set, rates: *rates, run, draw: Draw::Plain }, price: 0, version: VERSION, message: "" }),
                _ => {}
            }
        }
    }

    let collab = collab_at(collabs, now.day);
    let mut position = file
        .banners
        .iter()
        .flat_map(|entries| active(entries, now.day))
        .filter_map(|(content, _)| match content {
            Content::Capsule { position, .. } => Some(position + 1),
            _ => None,
        })
        .max()
        .unwrap_or(0);
    for capsule in catalog.capsules.iter().filter(|_| file.banners.is_none()) {
        let run = match capsule.kind {
            Kind::Season(name) => spans.run(name, now.day),
            Kind::Collab(name) => collab.filter(|active| active.name == name).map(|active| active.run),
            _ => None,
        };
        if let Some(run) = run {
            for &set in &capsule.sets {
                gatya_row(&mut rows, Row { kind: CAPSULE, slot: position, shown: Shown { set, rates: capsule.rates, run, draw: Draw::Plain }, price: 0, version: VERSION, message: "" });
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
}

fn gatya_row(rows: &mut String, row: Row) {
    let texts = if row.kind == CAPSULE { "\t\t" } else { "" };
    let _ = write!(rows, "{}\t{SWITCH}\t{}\t{SWITCH}\t{}\t0\t{}\t{}", calendar::stamp(row.shown.run.start), calendar::stamp(row.shown.run.end), row.version, row.kind, row.slot + 1);

    for _ in 0..row.slot {
        let _ = write!(rows, "\t-1{}\t{texts}", "\t0".repeat(13));
    }

    let _ = write!(rows, "\t{}\t{}\t0\t{}", row.shown.set, row.price, row.shown.draw.flags());
    for (tier, rate) in row.shown.rates.into_iter().enumerate() {
        let guaranteed = u32::from(tier == UBER && row.shown.draw == Draw::Guaranteed);
        let _ = write!(rows, "\t{rate}\t{guaranteed}");
    }
    let _ = writeln!(rows, "\t{}{texts}", row.message);
}

fn sale(catalog: &Catalog, now: Now, collabs: &[CollabRun], spans: &Spans, file: &Overrides) -> String {
    let endless = calendar::stamp(now.day + ENDLESS);
    let view = Run { start: now.day - 1, end: now.day + HORIZON };
    let mut rows = String::new();

    if file.events.is_none() {
        for tail in &catalog.recurring {
            let _ = writeln!(rows, "20200101\t0\t{endless}\t{SWITCH}\t{tail}");
        }

        for bundle in &catalog.bundles {
            for window in occurrences(bundle, spans, view) {
                dated(&mut rows, window, bundle.tail);
            }
        }
    }

    match &file.events {
        Some(entries) => {
            for (content, run) in active(entries, now.day) {
                if let Content::Ids(list) = content {
                    dated(&mut rows, span(run), &ids(list));
                }
            }
        }
        None => {
            for (window, tail) in random_events(catalog, view) {
                dated(&mut rows, window, tail);
            }
        }
    }

    match &file.missions {
        Some(entries) => {
            for (content, run) in active(entries, now.day) {
                if let Content::Ids(list) = content {
                    dated(&mut rows, span(run), &ids(list));
                }
            }
        }
        None => {
            for tail in &catalog.missions {
                let _ = writeln!(rows, "20200101\t0\t{endless}\t{SWITCH}\t{tail}");
            }
            for (window, tail) in random_missions(catalog, view) {
                dated(&mut rows, window, tail);
            }
        }
    }

    match &file.bonuses {
        Some(entries) => {
            for (content, run) in active(entries, now.day) {
                if let Content::Bonus { perk, maps } = content {
                    perk_rows(&mut rows, catalog, span(run), *perk, maps);
                }
            }
        }
        None => {
            for day in (view.start..view.end).filter(|day| (day + 4).rem_euclid(7) == WEDNESDAY) {
                perk_rows(&mut rows, catalog, span(Run { start: day, end: day + 1 }), Perk::Meownesday, &[]);
            }
            for (window, perk) in random_perks(view) {
                perk_rows(&mut rows, catalog, window, perk, &[]);
            }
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

fn span(run: Run) -> Window {
    Window { start: run.start, start_time: SWITCH, end: run.end, end_time: SWITCH }
}

fn perk_rows(rows: &mut String, catalog: &Catalog, window: Window, perk: Perk, maps: &[i32]) {
    let marker = match perk {
        Perk::Meownesday => {
            for list in &catalog.meownesday {
                dated(rows, window, &ids(list));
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
    dated(rows, window, &ids(&list));
}

fn ids<T: Display>(ids: &[T]) -> String {
    let mut tail = format!("{VERSION}\t0\t{}", ids.len());
    for id in ids {
        let _ = write!(tail, "\t{id}");
    }
    tail
}

fn dated(rows: &mut String, window: Window, tail: &str) {
    let _ = writeln!(rows, "{}\t{}\t{}\t{}\t{tail}", calendar::stamp(window.start), window.start_time, calendar::stamp(window.end), window.end_time);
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
        Kind::Season(RAINY) => (-1..=1)
            .filter_map(|shift| spans.run(RAINY, view.start + shift * 365).map(|run| Window { start: run.start, start_time: SWITCH, end: run.end, end_time: SWITCH }))
            .collect(),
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

fn random_events(catalog: &Catalog, view: Run) -> Vec<(Window, &'static str)> {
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

fn random_missions(catalog: &Catalog, view: Run) -> Vec<(Window, &'static str)> {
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
