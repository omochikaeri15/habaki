use std::sync::OnceLock;

use proxy::{log, packs};

const FILE: &str = "transfer.tsv";

static PAGE: OnceLock<bool> = OnceLock::new();

pub(crate) fn page() -> bool {
    PAGE.get().copied().or_else(|| packs::read(FILE).map(|bytes| *PAGE.get_or_init(|| parse(&String::from_utf8_lossy(&bytes))))).unwrap_or(true)
}

fn parse(text: &str) -> bool {
    let mut page = true;

    for line in text.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('#')) {
        let mut cells = line.split('\t').map(str::trim);
        let (Some(name), Some(state)) = (cells.next(), cells.next()) else {
            log::warn(&format!("ferry: {FILE}: '{line}' needs a switch and 'on' or 'off'; skipped"));
            continue;
        };

        let enabled = match state {
            "on" => true,
            "off" => false,
            _ => {
                log::warn(&format!("ferry: {FILE}: '{state}' is not 'on' or 'off'; '{name}' skipped"));
                continue;
            }
        };

        match name {
            "page" => page = enabled,
            _ => log::warn(&format!("ferry: {FILE}: there is no switch named '{name}'; skipped")),
        }
    }

    log::info(&format!("ferry: {FILE}: page {}", if page { "on" } else { "off" }));
    page
}
