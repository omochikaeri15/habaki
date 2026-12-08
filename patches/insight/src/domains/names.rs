use std::{
    ffi::{CStr, CString},
    sync::OnceLock,
};

use proxy::{log, packs, report};

use crate::common::{layout::Game, strings, tree};

const FILE: &str = "traits.tsv";
const MARK: &CStr = c"＠";
const WORD: usize = size_of::<usize>();
const ROW: usize = 3 * WORD;
const CELL: usize = 3 * WORD;
const LONGEST: usize = 32;

struct Trait {
    word: &'static str,
    key: usize,
    name: &'static str,
}

const TRAITS: [Trait; 2] = [Trait { word: "witch", key: 13, name: "Witch" }, Trait { word: "eva", key: 14, name: "EVA Angel" }];
const POPUPS: [&CStr; 2] = [c"potential_skill_name42", c"potential_skill_name43"];

static NAMES: OnceLock<[String; 2]> = OnceLock::new();

pub(super) fn fill(game: &Game) {
    let Some(rows) = rows(game.rows) else {
        return;
    };

    let pending: Vec<(usize, usize)> = TRAITS.iter().enumerate().filter_map(|(index, kind)| cells(rows, kind.key).filter(|&first| strings::bytes(first) == MARK.to_bytes()).map(|first| (index, first))).collect();

    if pending.is_empty() {
        return;
    }

    let names = names();

    for (index, first) in pending {
        let Ok(text) = CString::new(format!("Effective against {} enemies.", names[index])) else {
            continue;
        };

        unsafe { (game.assign)(first as *mut _, text.as_ptr()) };
        unsafe { (game.assign)((first + CELL) as *mut _, MARK.as_ptr()) };
    }
}

pub(super) fn popups(game: &Game) {
    if unsafe { (game.loaded as *const u8).read() } & 1 == 0 || tree::size(game.texts) == 0 {
        return;
    }

    for (key, name) in POPUPS.iter().zip(names()) {
        if let Ok(text) = CString::new(format!("Target {name}")) {
            tree::insert_text(game, game.texts, key, &text);
        }
    }
}

fn rows(vector: usize) -> Option<(usize, usize)> {
    let (begin, end) = unsafe { ((vector as *const usize).read(), ((vector + WORD) as *const usize).read()) };
    (begin != 0 && end > begin).then_some((begin, (end - begin) / ROW))
}

fn cells((begin, count): (usize, usize), key: usize) -> Option<usize> {
    if key >= count {
        return None;
    }

    let row = begin + key * ROW;
    let (first, end) = unsafe { ((row as *const usize).read(), ((row + WORD) as *const usize).read()) };
    (first != 0 && end >= first + 2 * CELL).then_some(first)
}

fn names() -> &'static [String; 2] {
    NAMES.get_or_init(read)
}

fn read() -> [String; 2] {
    let mut names = TRAITS.map(|kind| kind.name.to_owned());

    let Some(bytes) = packs::read(FILE) else {
        return names;
    };

    let text = String::from_utf8_lossy(&bytes);
    for (number, line) in text.trim_start_matches('\u{feff}').lines().enumerate().filter(|(_, line)| !line.trim().is_empty() && !line.trim_start().starts_with('#')) {
        match row(line) {
            Ok((index, name)) => names[index] = name,
            Err(reason) => {
                log::warn(&format!("insight: {FILE} line {}: {reason}; skipped", number + 1));
                report::skipped(FILE, number + 1, &reason);
            }
        }
    }

    log::info(&format!("insight: {FILE} names the traits {} and {}", names[0], names[1]));
    names
}

fn row(line: &str) -> Result<(usize, String), String> {
    let mut cells = line.split('\t').map(str::trim);
    let word = cells.next().unwrap_or_default();
    let index = TRAITS.iter().position(|kind| kind.word == word).ok_or_else(|| format!("'{word}' is not a trait; use witch or eva"))?;
    let name = cells.next().filter(|name| !name.is_empty()).ok_or_else(|| format!("{word} has no name"))?;

    if name.chars().count() > LONGEST {
        return Err(format!("the name '{name}' is longer than {LONGEST} characters"));
    }

    if name.chars().any(|c| c.is_control() || matches!(c, '<' | '>' | '|')) {
        return Err(format!("the name '{name}' holds a character the popup cannot show"));
    }

    if cells.any(|cell| !cell.is_empty()) {
        return Err(format!("'{line}' has more than two columns"));
    }

    Ok((index, name.to_owned()))
}
