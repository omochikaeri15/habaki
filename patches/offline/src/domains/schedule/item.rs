use std::fmt::{self, Display, Formatter, Write};

use proxy::Language;

use crate::{LANGUAGES, common::{calendar::Now, overrides::{Areas, Content}}};

use super::{
    Boosts, Clock, ENDLESS, FIRST, RAINY, Timed, VERSION, WEDNESDAY, active,
    catalog::{Kind, Tables, Window, tables},
    collabs::{CollabRun, collab_at, rolled},
    dated, game_day, kept,
    seasons::{SeasonRow, Spans, season_rows, season_spans},
    wrap,
};

const DAILY: u32 = 1;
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

pub(super) fn rows(local: Now, overrides: &Areas, boosts: Boosts) -> String {
    let now = game_day(local);
    let catalog = tables();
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
    for (id, timed) in logins(catalog, (now, local), &rolled(catalog, (now, local), overrides, boosts), (&season_spans(catalog, boosts), &seasons), overrides) {
        let title = login_title(catalog, &seasons, id);
        let days = timed.clock.map_or(Days::Every, Days::Clock);
        item_row(&mut rows, timed.header(), &Gift { event: LOGIN_EVENTS + id, days, item: id, amount: 0, title: &title, text: STAMPS_TEXT, progress: PROGRESS, bound: None, translations: &[] });
    }

    wrap(rows)
}

fn logins<'a>(catalog: &Tables, (now, local): (Now, Now), collabs: &[CollabRun], (spans, seasons): (&Spans, &[SeasonRow]), file: &'a Areas) -> Vec<(u32, Timed<'a>)> {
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

fn login_title(catalog: &Tables, seasons: &[SeasonRow], id: u32) -> String {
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
