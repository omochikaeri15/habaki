use std::{ptr, sync::OnceLock};

use proxy::{image, log, packs, report};

use super::CHAPTERS;

const FILE: &str = "eoc.tsv";
const ENERGY: [u8; 12] = [0, 0, 0, 0, 10, 0, 0, 0, 20, 0, 0, 0];
const STRENGTH: [u8; 12] = [0, 0, 0, 0, 5, 0, 0, 0, 30, 0, 0, 0];
const COST: Range = Range { low: 50, high: 1000, step: 50 };
const ENEMIES: Range = Range { low: 10, high: 10_000, step: 10 };
const EXTRA: Range = Range { low: 0, high: 999, step: 1 };
const TENTHS: i32 = 10;

struct Range {
    low: i32,
    high: i32,
    step: i32,
}

impl Range {
    fn describe(&self) -> String {
        match self.step {
            1 => format!("a whole number from {} to {}", self.low, self.high),
            step => format!("a multiple of {step} from {} to {}", self.low, self.high),
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Chapter {
    pub(super) cost: Option<i32>,
    strength: Option<i32>,
    pub(super) base: Option<i32>,
    energy: Option<i32>,
    pub(super) cannon: Option<i32>,
}

struct Tables {
    energy: usize,
    strength: usize,
}

static TABLES: OnceLock<Tables> = OnceLock::new();
static RULES: OnceLock<[Chapter; CHAPTERS]> = OnceLock::new();

pub(super) fn install(base: usize, energy: usize, strength: usize) -> bool {
    if !image::holds(base, energy, &ENERGY) || !image::holds(base, strength, &STRENGTH) {
        log::warn("triptych: the chapter energy and enemy strength tables do not match this build; eoc.tsv cannot change them");
        return false;
    }

    TABLES.set(Tables { energy: base + energy, strength: base + strength }).is_ok()
}

pub(super) fn current() -> Option<&'static [Chapter; CHAPTERS]> {
    RULES.get().or_else(|| packs::read(FILE).map(|bytes| RULES.get_or_init(|| load(&String::from_utf8_lossy(&bytes)))))
}

pub(super) fn chapter(index: usize) -> Option<Chapter> {
    current()?.get(index).copied()
}

fn load(text: &str) -> [Chapter; CHAPTERS] {
    let chapters = parse(text);

    for (index, chapter) in chapters.iter().enumerate() {
        log::info(&format!(
            "triptych: {FILE}: chapter {}: deploy cost {}, enemy strength {}, enemy base {}, energy {}, cannon recharge {}",
            index + 1,
            shown(chapter.cost, "", "%"),
            shown(chapter.strength, "", "%"),
            shown(chapter.base, "", "%"),
            shown(chapter.energy, "+", ""),
            shown(chapter.cannon, "+", " s"),
        ));
    }

    apply(&chapters);
    chapters
}

fn shown(value: Option<i32>, sign: &str, unit: &str) -> String {
    value.map_or_else(|| "vanilla".to_owned(), |value| format!("{sign}{value}{unit}"))
}

fn apply(chapters: &[Chapter; CHAPTERS]) {
    if chapters.iter().all(|chapter| chapter.energy.is_none() && chapter.strength.is_none()) {
        return;
    }

    let Some(tables) = TABLES.get() else {
        log::warn(&format!("triptych: {FILE} sets energy or enemy strength, but this build's tables could not be checked; they stay vanilla"));
        return;
    };

    for (index, chapter) in chapters.iter().enumerate() {
        if let Some(energy) = chapter.energy {
            unsafe { ptr::write_volatile((tables.energy + index * size_of::<i32>()) as *mut i32, energy) };
        }

        if let Some(strength) = chapter.strength {
            unsafe { ptr::write_volatile((tables.strength + index * size_of::<i32>()) as *mut i32, strength / TENTHS - TENTHS) };
        }
    }
}

fn parse(text: &str) -> [Chapter; CHAPTERS] {
    let mut chapters = [Chapter::default(); CHAPTERS];

    for (number, line) in text.trim_start_matches('\u{feff}').lines().enumerate().filter(|(_, line)| !line.trim().is_empty() && !line.trim_start().starts_with('#')) {
        match row(line) {
            Ok((index, chapter)) => chapters[index] = chapter,
            Err(reason) => {
                log::warn(&format!("triptych: {FILE} line {}: {reason}; skipped", number + 1));
                report::skipped(FILE, number + 1, &reason);
            }
        }
    }

    chapters
}

fn row(line: &str) -> Result<(usize, Chapter), String> {
    let mut cells = line.split('\t').map(str::trim);

    let index = cells
        .next()
        .and_then(|cell| cell.parse::<usize>().ok())
        .filter(|chapter| (1..=CHAPTERS).contains(chapter))
        .ok_or_else(|| format!("'{line}' does not start with a chapter from 1 to {CHAPTERS}"))?;

    let chapter = Chapter {
        cost: cell(cells.next(), "deploy cost", &COST)?,
        strength: cell(cells.next(), "enemy strength", &ENEMIES)?,
        base: cell(cells.next(), "enemy base health", &ENEMIES)?,
        energy: cell(cells.next(), "energy", &EXTRA)?,
        cannon: cell(cells.next(), "cannon recharge", &EXTRA)?,
    };

    if cells.any(|cell| !cell.is_empty()) {
        return Err(format!("'{line}' has more than six columns"));
    }

    Ok((index - 1, chapter))
}

fn cell(cell: Option<&str>, name: &str, range: &Range) -> Result<Option<i32>, String> {
    cell.filter(|text| !matches!(*text, "" | "-"))
        .map(|text| {
            text.parse::<i32>()
                .ok()
                .filter(|value| (range.low..=range.high).contains(value) && value % range.step == 0)
                .ok_or_else(|| format!("{name} '{text}' is not {}", range.describe()))
        })
        .transpose()
}
