use std::sync::OnceLock;

use proxy::{log, packs};

const FILE: &str = "boost.tsv";

#[derive(Clone, Copy)]
pub(crate) enum Boost {
    Club,
    Ad,
    Ticket,
}

struct Switches {
    club: bool,
    ad: bool,
    ticket: bool,
}

static SWITCHES: OnceLock<Switches> = OnceLock::new();

pub(crate) fn on(boost: Boost) -> bool {
    let Some(switches) = SWITCHES.get().or_else(|| packs::read(FILE).map(|bytes| SWITCHES.get_or_init(|| parse(&String::from_utf8_lossy(&bytes))))) else {
        return true;
    };

    match boost {
        Boost::Club => switches.club,
        Boost::Ad => switches.ad,
        Boost::Ticket => switches.ticket,
    }
}

fn parse(text: &str) -> Switches {
    let mut switches = Switches { club: true, ad: true, ticket: true };

    for line in text.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('#')) {
        let mut cells = line.split('\t').map(str::trim);
        let (Some(name), Some(state)) = (cells.next(), cells.next()) else {
            log::warn(&format!("offline: {FILE}: '{line}' needs a boost and 'on' or 'off'; skipped"));
            continue;
        };

        let enabled = match state {
            "on" => true,
            "off" => false,
            _ => {
                log::warn(&format!("offline: {FILE}: '{state}' is not 'on' or 'off'; '{name}' skipped"));
                continue;
            }
        };

        match name {
            "club" => switches.club = enabled,
            "ad" => switches.ad = enabled,
            "ticket" => switches.ticket = enabled,
            _ => log::warn(&format!("offline: {FILE}: there is no boost named '{name}'; skipped")),
        }
    }

    let state = |on: bool| if on { "on" } else { "off" };
    log::info(&format!("offline: {FILE}: club {}, ad {}, ticket {}", state(switches.club), state(switches.ad), state(switches.ticket)));
    switches
}
