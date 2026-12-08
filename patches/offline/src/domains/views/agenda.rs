use std::fmt::Write as _;

use super::page::{self, Icons, Picture, Rendered};

const PAGES: &str = "https://ponosgames.com/information/appli/battlecats/calendar/";
const FILE: &str = "index_auto_2.html";
const DAYS: usize = 7;
const KINDS: usize = 9;
const OWNABLE: usize = 2;
const PICTURED: [(&str, &str); 2] = [("c", ""), ("g", "_get")];
const HEAD: &str = "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0, maximum-scale=1.0, user-scalable=0\">";
const STYLE: &str = include_str!("../../../embed/web/agenda.css");
const SCRIPT: &str = include_str!("../../../embed/web/agenda.js");
const FILTERS: [(&str, &str); 11] = [
    ("ctg00", ""),
    ("ctg01", ""),
    ("ctg02", ""),
    ("ctg03", ""),
    ("ctg04", ""),
    ("ctg05", " name=\"clear_japan3\""),
    ("ctg06", " name=\"clear_world3\""),
    ("ctg07", ""),
    ("ctg08", ""),
    ("ctg_none", ""),
    ("ctg_incomplete", ""),
];
const SEPARATED: usize = 10;
const ICONS_NOTE: &str = "※ Icons displayed when a “Cat Unit” or “Evolution” have already been unlocked will be different in appearance.";
const NOTICE_INTRO: &str = "Select the checkbox to the left of an event’s name to receive an alert notice when it becomes available.<br>Selected notices will be saved upon closing the Event Calendar.";
const NOTICE_NOTES: [&str; 7] = [
    "You can set an alert on an event up to one week in advance.",
    "Once an upper limit for the number of set alerts is reached, no further alerts can be set.",
    "You will not receive alerts while actively playing the game.",
    "No alert will be given if the chosen event is currently active.",
    "Alerts may not be received if there are issues with your device's network status.",
    "The event schedule may change. If an alert has been set, the timing of the relevant alert may be rescheduled to match the new event time.",
    "Once all Superior Treasures in a given chapter have been collected, Treasure Fest events will no longer appear for that chapter.",
];
pub(super) fn page(url: &str) -> Option<Rendered> {
    let rest = url.strip_prefix(PAGES)?;
    let (path, _) = rest.split_once('?').unwrap_or((rest, ""));
    let (lang, file) = path.split_once('/')?;
    if file != FILE {
        return None;
    }

    Some(page::build("schedule page built", |icons| render(icons, lang)))
}

fn render(icons: &mut Icons, lang: &str) -> String {
    let mut html = String::new();
    let _ = write!(html, "{HEAD}<style>{STYLE}</style></head><body>");
    let _ = write!(html, "<div id=\"wrapper\"><div id=\"event\"><h3>Event Calendar</h3><article><div class=\"content\"><div class=\"block\"><p id=\"anc01\" class=\"cld_ttl01\">Event Schedule</p><div class=\"calender01\"><div class=\"cld_menu01\"><ul>");
    for _ in 0..DAYS {
        let _ = write!(html, "<li name=\"date_str\"></li>");
    }
    let _ = write!(html, "</ul></div><div class=\"filter_block\">");
    for (i, (value, name)) in FILTERS.iter().enumerate() {
        if i == SEPARATED {
            let _ = write!(html, "<p class=\"hr_line\"></p>");
        }
        let _ = write!(html, "<span class=\"filter_check\"{name}><label><input type=\"checkbox\" value=\"{value}\"></label></span> ");
    }
    let _ = write!(html, "</div>");
    for _ in 0..DAYS {
        let _ = write!(html, "<div class=\"cld_box01\"></div>");
    }
    let _ = write!(html, "<br><span class=\"fs76\">{ICONS_NOTE}</span></div><br><div><div><p id=\"anc03\" class=\"cld_ttl01\">Event Notice Settings</p></div>{NOTICE_INTRO}<div class=\"chk_block\"><div id=\"notification_settings\"></div></div><br><span class=\"fs76\">");
    for note in NOTICE_NOTES {
        let _ = write!(html, "※ {note}<br>");
    }
    let _ = write!(html, "</span></div><br></div></div></article></div></div><script>var PICS={{{}}};{SCRIPT}</script></body></html>", pictures(icons, lang));
    html
}

fn pictures(icons: &mut Icons, lang: &str) -> String {
    let mut found = String::new();
    for kind in 0..KINDS {
        for (key, tail) in PICTURED.iter().take(if kind < OWNABLE { PICTURED.len() } else { 1 }) {
            let picture = [lang, "en"].iter().find_map(|lang| icons.optional(&format!("category_icon{kind:02}{tail}_{lang}.png")));
            if let Some(Picture::Inline(data)) = picture {
                let _ = write!(found, "{key}{kind}:\"{data}\",");
            }
        }
    }
    found
}
