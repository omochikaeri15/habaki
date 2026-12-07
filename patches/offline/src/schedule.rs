use std::{
    collections::VecDeque,
    fmt::{self, Display, Formatter, Write},
};

use proxy::{Language, log};

use super::{
    LANGUAGES,
    calendar::{self, EPOCH, Now, SWITCH},
    catalog::{Bundle, Catalog, Kind, Window, catalog},
    overrides::{Content, Drawing, Entry, Hours, Overrides, Perk, STARTER_SLOTS, When},
    random::Stream,
};

const VERSION: &str = "150700\t999999\t0";
const GATE: &str = "999999\t999999\t0";
const NO_GACHA: &str = "This mod does not support the gacha system.";
const FIRST: i64 = calendar::day_of_stamp(20_200_101);
const DAILY: u32 = 1;
const STARTER_TYPE_FIELD: usize = 4;
const STARTER_SINGLE: &str = "2";
const STARTER_ELEVEN: &str = "3";
const STARTER_COUNT_FIELD: usize = 5;
const STARTER_ENTRY: usize = 15;
const STARTER_PRICE: usize = 1;
const LOGIN_EVENTS: u32 = 100_000;
const STAMPS: &str = "Login Stamps";
const STAMPS_TEXT: &str = "Log in each day for a new stamp";
const PROGRESS: (u32, u32) = (7, 0);
const MEOW_MEOW_DAY: u32 = 22;
const RARE_TICKET: u32 = 203;
const LEADERSHIP: u32 = 220;
const TICKET: Gift = Gift { event: 2, days: Days::Every, item: 202, amount: 1, title: "You can get a Cat Ticket everyday!", text: "Bonus for daily log in!<br>You got a Cat Ticket!", progress: PROGRESS, bound: None, translations: &TICKET_TRANSLATIONS };
const TICKET_TRANSLATIONS: [(Language, &str, &str); 5] = [
    (Language::Fr, "Obtiens un ticket Chapsule tous les jours !", "Bonus de connexion quotidienne !<br>Tu as reçu un ticket Chapsule !"),
    (Language::It, "Puoi avere un miaobiglietto ogni giorno!", "Bonus accesso giornaliero!<br>Tuo un miaobiglietto!"),
    (Language::De, "Du kannst täglich ein Katzenticket erhalten!", "Bonus für tägliche Anmeldung!<br>Du erhältst ein Katzenticket!"),
    (Language::Es, "¡Consigue un tique gatuno cada día!", "¡Bonus de lealtad!<br>Recibes un tique gatuno."),
    (Language::Th, "คุณรับตั๋วแมวได้ทุกวัน!", "โบนัสสำหรับล็อกอินรายวัน!<br>คุณได้รับตั๋วแมว!"),
];
const CLUB: Gift = Gift { event: 5100, days: Days::Every, item: 930, amount: 0, title: "Officer's Club Login Stamps!", text: "An exclusive Gold Card member's gift for you!<br>Enjoy another 30 Cat Food each day, up to 600 Cat Food total!", progress: PROGRESS, bound: None, translations: &CLUB_TRANSLATIONS };
const CLUB_TRANSLATIONS: [(Language, &str, &str); 5] = [
    (Language::Fr, "Tampons connexion du Club des officiers !", "Un cadeau exclusif grâce au pass en or !<br>Profite de 30 Miam en plus par jour et jusqu’à 600 Miam au total !"),
    (Language::It, "Timbri accesso Club Ufficiali!", "Un regalo esclusivo del Pass oro per te!<br>Altri 30 Friskat al giorno, per un totale di 600 Friskat in totale!"),
    (Language::De, "Offiziersklub-Anmeldestempel!", "Ein exklusives Geschenk für Goldpass-Mitglieder!<br>Viel Spaß mit täglich 30 Katzenbatzen bis maximal 600 Katzenbatzen!"),
    (Language::Es, "Sellos del Club de Oficiales", "¡Un regalo exclusivo para abonados al pase de oro!<br>Disfruta de 30 Friskas cada día, ¡hasta un total de 600!"),
    (Language::Th, "แสตมป์ล็อกอินสมาคมนายทหาร!", "ของขวัญสมาชิกบัตรทองเอ็กซ์คลูซีฟสำหรับคุณ!<br>รับอาหารแมวไปอีก 30 กระป๋องทุกวัน รวมสูงสุด 600 กระป๋อง!"),
];
const COMEBACK_TRANSLATIONS: [(Language, &str, &str); 5] = [
    (Language::Fr, "Tampons de retour !", "Ça faisait longtemps qu'on ne t'avait pas vu ! Reçois chaque<br> jour des cadeaux spéciaux pour te remercier de revenir !"),
    (Language::It, "Timbri bentornato!", "Chi si rivede! Ricompense speciali ogni giorno<br>come ringraziamento per il tuo ritorno!"),
    (Language::De, "Rückkehrstempel!", "Lange nicht gesehen! Hol dir jeden Tag Sondergeschenke<br>als Dankeschön für deine Rückkehr!"),
    (Language::Es, "¡Sellos de regreso!", "¡Cuánto tiempo! Disfruta de regalos especiales todos los días<br>como agradecimiento por volver a jugar."),
    (Language::Th, "แสตมป์คัมแบ็ก!", "ไม่ได้เจอกันนานเลยนะ! รับของขวัญสุดพิเศษไปเลยทุกวัน<br>เพื่อเป็นรางวัลขอบคุณที่กลับมาอีกครั้ง!"),
];
const RETURN_TRANSLATIONS: [(Language, &str, &str); 5] = [
    (Language::Fr, "Bonus de reconnexion\u{a0}!", "Un cadeau spécial pour les revenants\u{a0}!<br>Découvre la carte des niveaux légendaires\u{a0}!"),
    (Language::It, "Bonus accesso bentornato!", "Un regalo speciale per chi torna a giocare!<br>Scopri la mappa Livelli leggendari!"),
    (Language::De, "Rückkehr-Anmeldebonus", "Ein spezielles Geschenk für Rückkehrer!<br>Sieh dir die Karte für Legendäre Level an!"),
    (Language::Es, "De regreso: bonus de lealtad", "¡Un regalito para los que repiten!<br>Visita el mapa de Etapas de Leyenda."),
    (Language::Th, "โบนัสล็อกอินคัมแบ็ก!", "ของขวัญพิเศษต้อนรับผู้ที่กลับมาเล่นใหม่!<br>ลองไปดูแผนที่ด่านตำนานดูสิ!"),
];
const MEOW_MEOW: [Gift; 2] = [
    Gift { event: 2382, days: Days::Monthly(MEOW_MEOW_DAY), item: RARE_TICKET, amount: 1, title: "Meow Meow Day", text: "A free Rare Ticket every 22nd", progress: PROGRESS, bound: None, translations: &[] },
    Gift { event: 2383, days: Days::Monthly(MEOW_MEOW_DAY), item: LEADERSHIP, amount: 1, title: "Meow Meow Day", text: "A free Leadership every 22nd", progress: PROGRESS, bound: None, translations: &[] },
];
const WEDNESDAY_GIFT: [Gift; 1] = [
    Gift { event: 2502, days: Days::Weekly(1 << WEDNESDAY), item: LEADERSHIP, amount: 1, title: "Meow-nesday Gift", text: "A free Leadership every Wednesday", progress: (1, 0), bound: None, translations: &[] },
];
const COMEBACK: [Gift; 4] = [
    Gift { event: 51_177, days: Days::Every, item: 949, amount: 0, title: "Comeback Stamps!", text: "Long time no see! Enjoy special gifts each day<br>as a thank you reward for coming back!", progress: PROGRESS, bound: None, translations: &COMEBACK_TRANSLATIONS },
    Gift { event: 52_198, days: Days::Every, item: 35_030, amount: 0, title: "Comeback Log-In Bonus!", text: "A special gift for returners!<br>Check out the Legend Stages map!", progress: (100, 0), bound: Some((1100, 2)), translations: &RETURN_TRANSLATIONS },
    Gift { event: 52_199, days: Days::Every, item: 35_031, amount: 0, title: "Comeback Log-In Bonus!", text: "A special gift for returners!<br>Check out the Legend Stages map!", progress: (1100, 0), bound: Some((1300, 2)), translations: &RETURN_TRANSLATIONS },
    Gift { event: 52_200, days: Days::Every, item: 35_032, amount: 0, title: "Comeback Log-In Bonus!", text: "A special gift for returners!<br>Check out the Legend Stages map!", progress: (1300, 0), bound: Some((0, 0)), translations: &RETURN_TRANSLATIONS },
];
const NAMES: &[(&str, &str)] = &[
    ("new-year", "New Year"),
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
const CLUB_SALE: &str = "106";
pub(crate) const COLLAB_SWITCH: &str = "collab:";
pub(crate) const SEASON_SWITCH: &str = "season:";
const HALF_ENERGY: i32 = 112;
const TREASURE: i32 = 102;
const WEDNESDAY: i64 = 3;
const PERKS: [(Perk, &str, usize, &[i64]); 3] = [(Perk::Energy, "half energy", PERK_ODDS, &PERK_LENGTHS), (Perk::Xp, "half xp", XP_ODDS, &XP_LENGTHS), (Perk::Treasure, "treasure", PERK_ODDS, &PERK_LENGTHS)];
const PERIOD_DEFAULT: i64 = 120;
const ROTATE_MINUTES: i64 = 240;
const MIDNIGHT: u32 = 2400;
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
    ("new-year", 1225, 116),
];
const SEASON_MAPS: &str = include_str!("../data/seasons.tsv");

pub(crate) struct Files {
    pub(crate) sale: String,
    pub(crate) gatya: String,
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
enum Days<'a> {
    Every,
    Monthly(u32),
    Weekly(u32),
    Clock(Clock<'a>),
}

impl Display for Days<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Every => write!(formatter, "0"),
            Self::Monthly(day) => write!(formatter, "1\t0\t1\t{day}\t0\t0"),
            Self::Weekly(mask) => write!(formatter, "1\t0\t0\t{mask}\t0"),
            Self::Clock(clock) => write!(formatter, "1\t{clock}"),
        }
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

struct Gift<'a> {
    event: u32,
    days: Days<'a>,
    item: u32,
    amount: u32,
    title: &'a str,
    text: &'a str,
    progress: (u32, u32),
    bound: Option<(u32, u32)>,
    translations: &'a [(Language, &'a str, &'a str)],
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

pub(crate) fn generate(local: Now, overrides: &Overrides, boosts: Boosts) -> Files {
    let now = game_day(local);
    let catalog = catalog();
    let collabs = collabs(catalog, (now, local), overrides, boosts);
    let spans = season_spans(catalog, boosts);

    Files { sale: sale(catalog, (now, local), &collabs, &spans, overrides), gatya: gatya(catalog, (now, local), &collabs, &spans, (overrides, boosts.fests)) }
}

pub(crate) fn collab_known(name: &str) -> bool {
    collab_names(catalog()).contains(&name)
}

pub(crate) fn season_known(name: &str) -> bool {
    season_spans(catalog(), Boosts::ALL).holds(name)
}

pub(crate) fn items(local: Now, overrides: &Overrides, boosts: Boosts) -> String {
    let now = game_day(local);
    let catalog = catalog();
    let always = Window { start: FIRST, start_time: 0, end: now.day + ENDLESS, end_time: 0 };
    let mut rows = String::new();

    let daily = boosts.ticket.then_some(&TICKET).into_iter().chain(boosts.club.then_some(&CLUB));
    let monthly = MEOW_MEOW.iter().filter(|_| boosts.meow_meow);
    let weekly = WEDNESDAY_GIFT.iter().filter(|_| boosts.wednesday);
    let returning = COMEBACK.iter().filter(|_| boosts.comeback);
    for gift in daily.chain(monthly).chain(weekly).chain(returning) {
        item_row(&mut rows, always, gift);
    }

    let seasons = season_rows();
    for (id, timed) in logins(catalog, (now, local), &collabs(catalog, (now, local), overrides, boosts), (&season_spans(catalog, boosts), &seasons), overrides) {
        let title = login_title(catalog, &seasons, id);
        let days = timed.clock.map_or(Days::Every, Days::Clock);
        item_row(&mut rows, timed.header(), &Gift { event: LOGIN_EVENTS + id, days, item: id, amount: 0, title: &title, text: STAMPS_TEXT, progress: PROGRESS, bound: None, translations: &[] });
    }

    wrap(rows)
}

fn game_day(now: Now) -> Now {
    Now { day: calendar::game_day(now), ..now }
}

fn collabs(catalog: &Catalog, (now, local): (Now, Now), overrides: &Overrides, boosts: Boosts) -> Vec<CollabRun> {
    if !kept(overrides.banners.as_deref(), local) || !kept(overrides.events.as_deref(), local) || !boosts.collabs {
        return Vec::new();
    }

    let names: Vec<&'static str> = collab_names(catalog).into_iter().filter(|name| boosts.collab(name)).collect();
    collab_runs(&names, now.day + LOOKAHEAD)
}

fn logins<'a>(catalog: &Catalog, (now, local): (Now, Now), collabs: &[CollabRun], (spans, seasons): (&Spans, &[SeasonRow]), file: &'a Overrides) -> Vec<(u32, Timed<'a>)> {
    let collab = collab_at(collabs, now.day);
    let mut running: Vec<(u32, Timed)> = Vec::new();

    for (content, timed) in active(file.logins.as_deref().unwrap_or(&[]), local) {
        if let Content::Login(id) = content
            && !running.iter().any(|(taken, _)| taken == id)
        {
            running.push((*id, timed));
        }
    }

    if kept(file.logins.as_deref(), local) {
        for login in &catalog.logins {
            let run = match login.kind {
                Kind::Season(name) => spans.run(name, now.day),
                Kind::Collab(name) => collab.filter(|active| active.name == name).map(|active| active.run),
                _ => None,
            };
            if let Some(run) = run
                && !running.iter().any(|(taken, _)| *taken == login.id)
            {
                running.push((login.id, Timed { run, clock: None }));
            }
        }
        for row in seasons {
            if let Some(run) = row.run(spans, now.day) {
                for &id in &row.logins {
                    if !running.iter().any(|(taken, _)| *taken == id) {
                        running.push((id, Timed { run, clock: None }));
                    }
                }
            }
        }
    }

    running
}

fn login_title(catalog: &Catalog, seasons: &[SeasonRow], id: u32) -> String {
    let kind = catalog.logins.iter().find(|login| login.id == id).map(|login| login.kind).or_else(|| seasons.iter().find(|row| row.logins.contains(&id)).map(|row| Kind::Season(row.name)));
    kind.and_then(display_name).map_or_else(|| STAMPS.to_owned(), |name| format!("{name} {STAMPS}"))
}

fn display_name(kind: Kind) -> Option<&'static str> {
    let (Kind::Season(label) | Kind::Collab(label)) = kind else {
        return None;
    };
    NAMES.iter().find(|(key, _)| *key == label).map(|(_, name)| *name)
}

fn item_row(rows: &mut String, window: Window, gift: &Gift) {
    let translations: Vec<&(Language, &str, &str)> = gift.translations.iter().filter(|(language, _, _)| LANGUAGES.contains(language)).collect();
    let mut tail = String::new();
    if !translations.is_empty() || gift.bound.is_some() {
        let _ = write!(tail, "\t{}", translations.len());
        for (language, title, text) in translations {
            let _ = write!(tail, "\t{}\t{title}\t{text}", language.code());
        }
        tail.push_str("\t0");
        if let Some((value, mode)) = gift.bound {
            let _ = write!(tail, "\t{value}\t{mode}");
        }
    }
    let (progress, mode) = gift.progress;
    dated(rows, window, &format!("{VERSION}\t{}\t{}\t{}\t{}\t{}\t{}\t{progress}\t{mode}\t{DAILY}{tail}", gift.days, gift.event, gift.item, gift.amount, gift.title, gift.text));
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

fn listed(rows: &mut String, area: Option<&[Entry]>, local: Now) {
    for (content, timed) in active(area.unwrap_or(&[]), local) {
        if let Content::Ids(list) = content {
            dated(rows, timed.header(), &timed_ids(timed.clock, list));
        }
    }
}

fn file_slots(local: Now, entries: &[Entry]) -> Vec<(usize, Shown, &str, Option<Clock<'_>>)> {
    active(entries, local)
        .filter_map(|(content, timed)| match content {
            Content::Banner { slot, set, rates, text, draw } => Some((*slot, Shown { set: *set, rates: *rates, run: timed.run, draw: Draw::chosen(*draw, timed.run) }, text.as_str(), timed.clock)),
            _ => None,
        })
        .collect()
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

fn season_spans(catalog: &Catalog, boosts: Boosts) -> Spans {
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
    fn holds(&self, name: &str) -> bool {
        self.0.iter().any(|(season, _, _)| *season == name)
    }

    fn run(&self, name: &str, day: i64) -> Option<Run> {
        let &(_, start, end) = self.0.iter().find(|(season, _, _)| *season == name)?;
        yearly(start, end, day)
    }

    fn runs(&self, name: &str, view: Run) -> Vec<Run> {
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

struct SeasonRow {
    name: &'static str,
    part: Option<(u32, u32)>,
    ids: Vec<u32>,
    logins: Vec<u32>,
}

impl SeasonRow {
    fn run(&self, spans: &Spans, day: i64) -> Option<Run> {
        self.part.filter(|_| spans.holds(self.name)).map_or_else(|| spans.run(self.name, day), |(start, end)| yearly(start, end, day))
    }

    fn runs(&self, spans: &Spans, view: Run) -> Vec<Run> {
        self.part.filter(|_| spans.holds(self.name)).map_or_else(|| spans.runs(self.name, view), |(start, end)| yearly_runs(start, end, view))
    }
}

fn season_rows() -> Vec<SeasonRow> {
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

fn overrides(catalog: &Catalog, collabs: &[CollabRun], spans: &Spans, day: i64) -> Vec<Shown> {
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

fn slots(catalog: &Catalog, now: Now, collabs: &[CollabRun], spans: &Spans, fests: bool) -> Vec<Shown> {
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

fn pick(catalog: &Catalog, stream: &mut Stream, day: i64, last_seen: &[i64], (busy, fests): (&[usize], bool)) -> usize {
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

fn gatya(catalog: &Catalog, (now, local): (Now, Now), collabs: &[CollabRun], spans: &Spans, (file, fests): (&Overrides, bool)) -> String {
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

fn sale(catalog: &Catalog, (now, local): (Now, Now), collabs: &[CollabRun], spans: &Spans, file: &Overrides) -> String {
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

fn span(run: Run) -> Window {
    Window { start: run.start, start_time: SWITCH, end: run.end, end_time: SWITCH }
}

fn perk_rows(rows: &mut String, catalog: &Catalog, (window, clock): (Window, Option<Clock>), perk: Perk, maps: &[i32]) {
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

fn starter_special(tail: &str) -> bool {
    matches!(tail.split('\t').nth(STARTER_TYPE_FIELD), Some(STARTER_SINGLE | STARTER_ELEVEN))
}

fn starter_slots(file: &Overrides) -> u8 {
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
