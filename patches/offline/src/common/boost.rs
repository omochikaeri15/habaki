use std::sync::OnceLock;

use proxy::{log, packs, report};

use crate::domains::schedule::{self, Boosts, COLLAB_SWITCH, SEASON_SWITCH};

const FILE: &str = "boost.tsv";

#[derive(Clone, Copy)]
pub(crate) enum Switch {
    Club,
    Ad,
    Report,
}

struct Switches {
    club: bool,
    ad: bool,
    ticket: bool,
    report: bool,
    collabs: bool,
    fests: bool,
    meow_meow: bool,
    wednesday: bool,
    comeback: bool,
    off: Vec<String>,
}

static SWITCHES: OnceLock<Switches> = OnceLock::new();

pub(crate) fn on(boost: Switch) -> bool {
    switches().is_none_or(|switches| match boost {
        Switch::Club => switches.club,
        Switch::Ad => switches.ad,
        Switch::Report => switches.report,
    })
}

pub(crate) fn schedule() -> Boosts<'static> {
    switches().map_or(Boosts::ALL, |switches| Boosts {
        ticket: switches.ticket,
        club: switches.club,
        collabs: switches.collabs,
        fests: switches.fests,
        meow_meow: switches.meow_meow,
        wednesday: switches.wednesday,
        comeback: switches.comeback,
        off: &switches.off,
    })
}

fn switches() -> Option<&'static Switches> {
    SWITCHES.get().or_else(|| packs::read(FILE).map(|bytes| SWITCHES.get_or_init(|| parse(&String::from_utf8_lossy(&bytes)))))
}

fn parse(text: &str) -> Switches {
    let mut switches = Switches { club: true, ad: true, ticket: true, report: true, collabs: true, fests: true, meow_meow: true, wednesday: true, comeback: true, off: Vec::new() };
    let mut off: Vec<&str> = Vec::new();

    let lines = text.trim_start_matches('\u{feff}').lines().map(str::trim).enumerate().filter(|(_, line)| !line.is_empty() && !line.starts_with('#'));
    for (number, line) in lines {
        let skip = |reason: &str| {
            log::warn(&format!("offline: {FILE} line {}: {reason}; skipped", number + 1));
            report::skipped(FILE, number + 1, reason);
        };

        let mut cells = line.split('\t').map(str::trim);
        let (Some(name), Some(state)) = (cells.next(), cells.next()) else {
            skip("a line needs a boost and 'on' or 'off'");
            continue;
        };

        let enabled = match state {
            "on" => true,
            "off" => false,
            _ => {
                skip(&format!("'{state}' is not 'on' or 'off'"));
                continue;
            }
        };

        let named = name.strip_prefix(COLLAB_SWITCH).map(schedule::collab_known).or_else(|| name.strip_prefix(SEASON_SWITCH).map(schedule::season_known));
        match (name, named) {
            ("club", _) => switches.club = enabled,
            ("ad", _) => switches.ad = enabled,
            ("ticket", _) => switches.ticket = enabled,
            ("report", _) => switches.report = enabled,
            ("collab", _) => switches.collabs = enabled,
            ("fest", _) => switches.fests = enabled,
            ("meowmeow", _) => switches.meow_meow = enabled,
            ("wednesday", _) => switches.wednesday = enabled,
            ("comeback", _) => switches.comeback = enabled,
            (_, Some(true)) => switches.off.retain(|listed| listed != name),
            (_, Some(false)) => {
                skip(&format!("there is no collab or season named '{name}'"));
                continue;
            }
            (_, None) => {
                skip(&format!("there is no boost named '{name}'"));
                continue;
            }
        }

        off.retain(|listed| *listed != name);
        if !enabled {
            off.push(name);
            if named.is_some() {
                switches.off.push(name.to_owned());
            }
        }
    }

    log::info(&format!("offline: {FILE}: {}", if off.is_empty() { "everything on".to_owned() } else { format!("off: {}", off.join(", ")) }));
    switches
}
