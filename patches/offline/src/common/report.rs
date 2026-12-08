use std::{ffi::CString, fmt::Write};

use proxy::{log, report};

use crate::domains::club;

use super::{boost::{self, Switch}, screen};

const HEADING: &str = "Some mod file lines were skipped:";
const BREAK: &str = "<br>";
const LISTED: usize = 8;
const WIDTH: usize = 80;
const CUT: &str = "...";

pub(super) fn settle() {
    if !report::waiting() || !boost::on(Switch::Report) || !screen::idle() {
        return;
    }

    let (text, count) = report::take(|entries| (compose(entries), entries.len()));
    let shown = CString::new(text).is_ok_and(|text| club::say(&text));
    if shown {
        log::info(&format!("offline: {count} skipped mod file lines are listed in a message at the main menu"));
    } else {
        log::warn(&format!("offline: the game's message could not be shown; {count} skipped mod file lines are in this log only"));
    }
}

fn compose(entries: &[String]) -> String {
    let mut text = String::from(HEADING);

    for entry in entries.iter().take(LISTED) {
        text.push_str(BREAK);
        text.extend(plain(entry));
    }

    if entries.len() > LISTED {
        let _ = write!(text, "{BREAK}and {} more", entries.len() - LISTED);
    }

    text
}

fn plain(entry: &str) -> impl Iterator<Item = char> {
    let long = entry.chars().count() > WIDTH;
    let kept = if long { WIDTH - CUT.len() } else { WIDTH };

    entry
        .chars()
        .take(kept)
        .map(|c| match c {
            '<' => '[',
            '>' => ']',
            c if c.is_control() => ' ',
            c => c,
        })
        .chain(CUT.chars().filter(move |_| long))
}
