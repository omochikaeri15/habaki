use std::{
    cell::OnceCell,
    fmt::Write as _,
    sync::{Mutex, OnceLock},
};

use proxy::log;

use super::page::{self, Icons, Page, Picture, escape};

const PAGES: &str = "https://ponosgames.com/information/appli/battlecats/stage/";
const XP: u32 = 6;
const WAR_FUNDS: u32 = 207;
const UNITS: u32 = 1000;
const CAT_PRINCESS: (u32, u32) = (1002, 27);
const TRUE_FORMS: u32 = 10_001;
const ORBS: u32 = 30_000;
const ORB: &str = "Talent Orb";
const ORB_LIST: &str = "equipmentlist.json";
const ORB_GRADES: &str = "equipmentgrade.csv";
const SLOT: &str = "%@";
const ENEMY_SHIFT: u32 = 2;
const UNLISTED_ENEMY: u32 = 21;
const DROPS_FROM: usize = 5;
const RULE: usize = 8;
const TIMED_END: usize = 15;
const PICK_ONE_ONCE: i32 = -3;
const PICK_ONE_AGAIN: i32 = -4;
const ONCE_RULES: [i32; 2] = [1, 2];
const UNKNOWN: &str = "icon_hatena.png";
const RADAR: &str = "gatyaitemD_01_f.png";
const SHEET: &str = "img031";
const BADGE: &str = "display:inline-block;width:90px;height:20px;background-position:-86px -229px;vertical-align:middle;zoom:.7;margin:0 0 0 4px";
const MEDAL: &str = "display:inline-block;width:49px;height:73px;background-position:-433px -137px;vertical-align:middle;zoom:.5;margin:0 4px 0 0";
const STYLE: &str = "#level_star,#clear_flag{display:none!important}*{margin:0;padding:0}html,body{height:100%}body{font-family:sans-serif;line-height:1.8;font-size:10px;text-align:center;background:#000}img{border:none;max-width:100%;height:auto;vertical-align:middle}table{border-collapse:collapse;border-spacing:0;font-size:1em}table th{font-weight:normal;vertical-align:top}ul{list-style:none}article{text-align:left;margin:0 auto;min-height:100%;background:#fff;max-width:640px}article .block{margin:0 10px 5px 10px;position:relative;background:#fff}h2{font-size:140%;font-weight:bold;color:#fff;padding:7px 10px;background:linear-gradient(to bottom,#383838 0%,#191919 26%,#000 51%,#191919 83%,#1e1e1e 100%)}.all{text-align:right;padding:5px 10px 0 10px}.name{padding:5px 0 3px 0}.stage{background:#09a1fc;color:#fff;border-radius:5px;padding:2px 5px;margin:0 5px 0 0}.drop{background:#019e1b;color:#fff;border-radius:5px;padding:2px 5px;margin:0 5px 0 0;white-space:nowrap}.nodrop{background:#f62929;color:#fff;border-radius:5px;padding:2px 5px;margin:0 5px 0 0;white-space:nowrap}.clear{background:#f0a000;color:#fff;border-radius:5px;padding:2px 6px;margin:0 0 0 6px;font-size:70%;vertical-align:middle}.nocont{background:#555;color:#fff;border-radius:5px;padding:2px 5px;margin:0 0 0 4px;font-size:90%}.sheet{background-repeat:no-repeat}.chest{display:inline-block;overflow:hidden;width:26px;aspect-ratio:76/67;vertical-align:middle;margin:0 3px 0 0}.chest img{display:block;width:168.421%;max-width:none;margin:-39.474% 0 0 -34.211%}.reward{float:right;margin:4px 0 0 0}.star{color:#f0c000;font-size:90%}.star.off{color:#999}.table_style{clear:both;text-align:center;width:100%;border:solid #ccc 1px;margin:0 auto}.table_style th{text-align:left;padding:4px;background:#f1f1f1;border-right:solid #ccc 1px;border-bottom:solid #ccc 1px;vertical-align:top;width:20%}.table_style td{text-align:left;padding:4px;border-right:solid #ccc 1px;border-bottom:solid #ccc 1px}.table_style td div img{width:32px;margin:1px}.desc{background:#fff;color:#000;margin:5px;padding:0 5px}";
const SCRIPT: &str = "function setCurrentStageIndex(index){for(var i=0;i<=index;i++){var e=document.getElementById('stage'+i+'_block');if(e!=undefined){e.style.display='block'}}if(index>=100){var s=document.getElementById('level_star');if(s!=undefined){var str='';for(var i=0;i<4;i++){str+=i<parseInt(index/100)?'<span class=\"star on\">\u{2605}</span>':'<span class=\"star off\">\u{2606}</span>'}s.innerHTML=str}}}function setData(key,value){var k=document.getElementById(key+'_key');var v=document.getElementById(key+'_value');if(k!=undefined&&v!=undefined){k.style.display='inline';v.style.display='inline';v.innerHTML=value}}function enableData(id){var e=document.getElementById(id);if(e!=undefined){e.style.display=''}}";

struct Family {
    letter: &'static str,
    data: &'static str,
    names: &'static str,
    stages: &'static str,
    base: u32,
    cost: &'static str,
}

const FAMILIES: &[Family] = &[
    Family { letter: "N", data: "N", names: "RN", stages: "RN", base: 0, cost: "Energy" },
    Family { letter: "S", data: "S", names: "RS", stages: "RS", base: 1, cost: "Energy" },
    Family { letter: "C", data: "C", names: "RC", stages: "RC", base: 2, cost: "Energy" },
    Family { letter: "T", data: "T", names: "RT", stages: "RT", base: 6, cost: "Energy" },
    Family { letter: "V", data: "V", names: "RV", stages: "RV", base: 7, cost: "Energy" },
    Family { letter: "R", data: "R", names: "RR", stages: "RR", base: 11, cost: "Energy" },
    Family { letter: "M", data: "M", names: "RM", stages: "RM", base: 12, cost: "Energy" },
    Family { letter: "NA", data: "NA", names: "RNA", stages: "RNA", base: 13, cost: "Energy" },
    Family { letter: "B", data: "B", names: "RB", stages: "RB", base: 14, cost: "Required Catamins" },
    Family { letter: "D", data: "D", names: "RD", stages: "RD", base: 16, cost: "Energy" },
    Family { letter: "A", data: "A", names: "RA", stages: "RA", base: 24, cost: "Energy" },
    Family { letter: "H", data: "H", names: "RH", stages: "RH", base: 25, cost: "Energy" },
    Family { letter: "CA", data: "CA", names: "RCA", stages: "RCA", base: 27, cost: "Energy" },
    Family { letter: "DM", data: "DM", names: "DM", stages: "DM", base: 30, cost: "Energy" },
    Family { letter: "Q", data: "Q", names: "RQ", stages: "RQ", base: 31, cost: "Energy" },
    Family { letter: "L", data: "L", names: "L", stages: "L", base: 33, cost: "Energy" },
    Family { letter: "ND", data: "ND", names: "RND", stages: "RND", base: 34, cost: "Energy" },
    Family { letter: "SR", data: "SR", names: "RSR", stages: "RSR", base: 36, cost: "Energy" },
    Family { letter: "G", data: "G", names: "G", stages: "G", base: 37, cost: "Energy" },
];

struct Drop {
    chance: u32,
    item: u32,
    amount: u32,
}

enum Rewards {
    Nothing,
    Treasure { rule: i32, drops: Vec<Drop> },
    Timed { drop: Drop },
}

struct Stage {
    cost: u32,
    rewards: Rewards,
}

struct Map<'a> {
    lang: &'a str,
    family: &'static Family,
    title: String,
    names: Vec<String>,
    difficulty: Vec<u32>,
    items: Vec<String>,
    orbs: OnceCell<Vec<Option<String>>>,
    stages: Vec<Stage>,
    enemies: Vec<Vec<u32>>,
}

struct Orb {
    grade: Option<usize>,
    effect: Option<usize>,
    target: Option<usize>,
}

static ITEM_NAMES: Mutex<Vec<(String, Vec<String>)>> = Mutex::new(Vec::new());
static DROP_UNITS: OnceLock<Vec<(u32, u32)>> = OnceLock::new();

pub(crate) fn page(url: &str) -> Option<Page> {
    let rest = url.strip_prefix(PAGES)?;
    let (path, _) = rest.split_once('?').unwrap_or((rest, ""));
    let mut parts = path.split('/');
    let lang = parts.next()?;
    let file = parts.next()?.strip_suffix(".html")?;
    let digits = file.trim_start_matches(|c: char| c.is_ascii_alphabetic());
    let letter = &file[..file.len() - digits.len()];
    let map: u32 = digits.parse().ok()?;
    let family = FAMILIES.iter().find(|family| family.letter == letter)?;
    let global = family.base * 1000 + map;

    let stages = load_stages(&format!("MapStageData{}_{map:03}.csv", family.data))?;
    let names: Vec<String> = page::localized(lang, |lang| format!("StageName_{}_{lang}.csv", family.names))
        .and_then(|text| text.lines().filter(|line| !line.trim().is_empty()).nth(map as usize).map(str::to_string))
        .map(|line| line.split('|').map(str::trim).take_while(|cell| !cell.is_empty() && *cell != "＠").map(str::to_string).collect())
        .unwrap_or_default();
    let title = page::localized(lang, |lang| format!("Map_Name_{lang}.csv"))
        .or_else(|| page::text("Map_Name.csv"))
        .and_then(|text| text.lines().find_map(|line| line.split_once('|').filter(|(id, _)| id.trim() == global.to_string()).map(|(_, name)| name.trim().to_string())))
        .unwrap_or_else(|| format!("{letter}{map:03}"));
    let difficulty: Vec<u32> = page::text("difficulty_level.tsv")
        .and_then(|text| text.lines().find(|line| line.split('\t').next().is_some_and(|id| id.trim() == global.to_string())).map(|line| line.split('\t').skip(1).filter_map(|cell| cell.trim().split('.').next().and_then(|whole| whole.parse().ok())).collect()))
        .unwrap_or_default();
    let items = item_names(lang);
    if title.starts_with(letter) && title.len() == letter.len() + 3 {
        log::warn(&format!("offline: no map name for {global} in Map_Name_{lang}.csv; the page is titled {title}"));
    }
    let enemies = (0..stages.len()).map(|i| enemies(&format!("stage{}{map:03}_{i:02}.csv", family.stages))).collect();

    let what = format!("stage page {letter}{map:03} built with {} stages", stages.len());
    let content = Map { lang, family, title, names, difficulty, items, orbs: OnceCell::new(), stages, enemies };
    Some(page::build(&what, |icons| render(&content, icons)))
}

fn render(map: &Map, icons: &mut Icons) -> String {
    let lang = map.lang;
    let sheet = [lang, "en"].iter().find_map(|lang| icons.picture(&format!("{SHEET}_{lang}.png")));
    let (backdrop, tag) = match &sheet {
        Some(Picture::Inline(data)) => (format!(".sheet{{background-image:url({data})}}"), String::new()),
        Some(Picture::Deferred(key)) => (String::new(), format!(" data-icon=\"{key}\"")),
        None => (String::new(), String::new()),
    };
    let radar = icons.img(RADAR, " alt=\"\"").map_or_else(|| "<span class=\"nodrop\">▣</span>".to_string(), |img| format!("<span class=\"chest\">{img}</span>"));
    let medal = if sheet.is_none() { String::new() } else { format!("<span class=\"sheet\"{tag} style=\"{MEDAL}\"></span>") };
    let badge = if sheet.is_none() { "<span class=\"nocont\">No Continues!</span>".to_string() } else { format!("<span class=\"sheet\"{tag} style=\"{BADGE}\"></span>") };

    let mut html = String::new();
    let _ = write!(html, "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0, maximum-scale=1.0, user-scalable=0\"><style>{STYLE}{backdrop}{}</style><script>{SCRIPT}{}</script></head><body><article>", icons.style(), icons.script());
    let _ = write!(html, "<h2>{}<span id=\"level_star\"></span><span id=\"clear_flag\" style=\"display:none;\"><span class=\"clear\">CLEAR</span></span></h2><p class=\"all\">Total Stages: {}</p>", escape(&map.title), map.stages.len());

    for (i, stage) in map.stages.iter().enumerate() {
        let name = map.names.get(i).map_or_else(|| format!("Stage {}", i + 1), |name| escape(name));
        let timed = matches!(stage.rewards, Rewards::Timed { .. });
        let reward = if timed { format!("<p class=\"reward\">{medal}</p>") } else { String::new() };
        let _ = write!(html, "<div id=\"stage{i}_block\" class=\"block\" style=\"display:none;\">{reward}<div><p class=\"name\"><span class=\"stage\">{name}</span><span id=\"stage{i}_no_continue\" style=\"display:none;\">{badge}</span></p></div>");
        let _ = write!(html, "<table class=\"table_style\"><tr><th>{}</th><td>{}</td></tr>", map.family.cost, stage.cost);
        if let Some(stars) = map.difficulty.get(i) {
            let _ = write!(html, "<tr><th>Difficulty</th><td>★{stars}</td></tr>");
        }
        let _ = write!(html, "<tr><th>Drop Rewards</th><td>{}</td></tr>", rewards(i, &stage.rewards, map, &radar));

        let unknown = icons.img(UNKNOWN, " width=32").unwrap_or_else(|| "<span class=\"nodrop\">?</span>".to_string());
        let faces: Vec<String> = map.enemies.get(i).map(Vec::as_slice).unwrap_or_default().iter().filter_map(|id| icons.img(&format!("enemy_icon_{id:03}.png"), " width=32")).collect();
        let hidden: String = faces.iter().map(|_| unknown.as_str()).collect();
        let known: String = faces.concat();
        let _ = write!(html, "<tr id='stage{i}_enemy_list' style='display: none;'><th>Enemies Appearing</th><td><div id='stage{i}_enemy_list_1' style='display: none;'>{known}</div><div id='stage{i}_enemy_list_0' style='display: none;'>{hidden}</div></td></tr></table></div>");
    }

    let _ = write!(html, "<div class=\"desc\"><ul><li>※If the {radar} mark appears next to a stage's listed reward, a Treasure Radar may be used for a 100% chance to receive it upon Stage Clear.</li><li>※If the {medal} mark indicates that Timed Score rewards are available.</li><li>※The likeliness of receiving a given reward increases as follows: Extremely small &lt; Rare &lt; Unlikely &lt; Likely &lt; Guaranteed.</li><li>※Drop reward info shown is for Level 1 stages.</li></ul></div></article></body></html>");
    html
}

fn load_stages(file: &str) -> Option<Vec<Stage>> {
    let text = page::text(file)?;
    let mut lines = text.lines().map(|line| line.split("//").next().unwrap_or("").trim()).filter(|line| !line.is_empty());
    lines.next()?;
    lines.next()?;

    let mut stages = Vec::new();
    for line in lines {
        let cells: Vec<i64> = line.split(',').map(str::trim).filter(|cell| !cell.is_empty()).filter_map(|cell| cell.parse().ok()).collect();
        if cells.first() == Some(&-1) && cells.len() == 1 {
            break;
        }
        if cells.len() < 2 {
            continue;
        }
        let cost = u32::try_from(cells[0]).unwrap_or(0);
        stages.push(Stage { cost, rewards: rewards_of(&cells) });
    }
    Some(stages)
}

fn rewards_of(cells: &[i64]) -> Rewards {
    let drop = |at: usize| {
        let read = |i: usize| cells.get(at + i).copied().unwrap_or(0);
        Drop { chance: u32::try_from(read(0)).unwrap_or(0), item: u32::try_from(read(1)).unwrap_or(u32::MAX), amount: u32::try_from(read(2)).unwrap_or(0) }
    };
    if cells.len() <= DROPS_FROM + 2 {
        return Rewards::Nothing;
    }
    let first = drop(DROPS_FROM);
    if cells.len() > TIMED_END && cells[RULE..TIMED_END].iter().all(|cell| *cell == -2) {
        return Rewards::Timed { drop: first };
    }
    if first.chance == 0 || first.item == u32::MAX {
        return Rewards::Nothing;
    }
    let rule = cells.get(RULE).copied().and_then(|rule| i32::try_from(rule).ok()).unwrap_or(-1);
    let mut drops = vec![first];
    if cells.len() > RULE + 1 {
        drops.extend(cells[RULE + 1..].chunks(3).filter(|chunk| chunk.len() == 3).map(|chunk| Drop { chance: u32::try_from(chunk[0]).unwrap_or(0), item: u32::try_from(chunk[1]).unwrap_or(u32::MAX), amount: u32::try_from(chunk[2]).unwrap_or(0) }).filter(|drop| drop.item != u32::MAX));
    }
    Rewards::Treasure { rule, drops }
}

fn rewards(i: usize, rewards: &Rewards, map: &Map, radar: &str) -> String {
    let flags = |once: bool| if once { format!("(Once)<span class=\"nodrop\" id=\"stage{i}_get_item_0\" style=\"display:none;\">Available</span><span class=\"drop\" id=\"stage{i}_get_item_1\" style=\"display:none;\">Acquired!</span>") } else { "(Unlimited)".to_string() };
    let unit = |drop: &Drop| (UNITS..ORBS).contains(&drop.item);
    match rewards {
        Rewards::Nothing => "Nothing here...".to_string(),
        Rewards::Treasure { rule, drops } if *rule == PICK_ONE_ONCE || *rule == PICK_ONE_AGAIN => {
            let mut out = format!("Receive one of the Item Rewards below :{}<br>", flags(*rule == PICK_ONE_ONCE));
            for drop in drops {
                let _ = write!(out, "・{}<br>", prize(drop, map));
            }
            out
        }
        Rewards::Treasure { rule, drops } => {
            let mut out = String::new();
            for (tier, drop) in drops.iter().enumerate() {
                let once = unit(drop) || (tier == 0 && ONCE_RULES.contains(rule));
                let _ = write!(out, "{radar}{} chance to pick up {}{}<br>", likelihood(drop.chance), prize(drop, map), flags(once));
            }
            if drops.len() > 1 && *rule >= 0 {
                out.push_str("※Only one reward can be received per clear.");
            }
            out
        }
        Rewards::Timed { drop } if drop.chance == 0 || drop.item == u32::MAX => "Nothing here...".to_string(),
        Rewards::Timed { drop } => format!("{} chance to pick up {}{}<br>", likelihood(drop.chance), prize(drop, map), flags(unit(drop))),
    }
}

fn likelihood(chance: u32) -> &'static str {
    match chance {
        100.. => "Guaranteed",
        20..100 => "Likely",
        10..20 => "Unlikely",
        5..10 => "Rare",
        _ => "Extremely small",
    }
}

fn prize(drop: &Drop, map: &Map) -> String {
    let lang = map.lang;
    if drop.item >= ORBS {
        let name = map.orbs.get_or_init(|| orb_names(lang)).get((drop.item - ORBS) as usize).and_then(Option::as_deref).unwrap_or(ORB);
        return if drop.amount > 0 { format!("{}×{}", escape(name), drop.amount) } else { escape(name) };
    }
    if drop.item >= TRUE_FORMS {
        return escape(&format!("{}'s True Form", unit_name(drop.item - TRUE_FORMS, lang)));
    }
    if drop.item >= UNITS {
        let unit = if drop.item == CAT_PRINCESS.0 { CAT_PRINCESS.1 } else { DROP_UNITS.get_or_init(load_drop_units).iter().find(|(item, _)| *item == drop.item).map_or(drop.item - UNITS, |(_, unit)| *unit) };
        return escape(&unit_name(unit, lang));
    }
    let name = map.items.get(drop.item as usize).filter(|name| !name.is_empty()).cloned().unwrap_or_else(|| if drop.item == XP { "XP".to_string() } else { format!("Item {}", drop.item) });
    if drop.item == XP || drop.item == WAR_FUNDS {
        return format!("{}＋{}", escape(&name), grouped(drop.amount));
    }
    format!("{}×{}", escape(&name), drop.amount)
}

fn unit_name(unit: u32, lang: &str) -> String {
    page::localized(lang, |lang| format!("Unit_Explanation{}_{lang}.csv", unit + 1)).and_then(|text| text.lines().next().and_then(|line| line.split('|').next()).map(|name| name.trim().to_string())).filter(|name| !name.is_empty()).unwrap_or_else(|| format!("Cat {unit}"))
}

fn orb_names(lang: &str) -> Vec<Option<String>> {
    let effects = page::localized(lang, |lang| format!("equipment_explonation_{lang}.tsv")).map(|text| column(&text, '\t', 0));
    let targets = page::localized(lang, |lang| format!("attribute_explonation_{lang}.tsv")).map(|text| column(&text, '\t', 0));
    let grades = page::text(ORB_GRADES).map(|text| column(&text, ',', 3));
    let Some((((list, effects), targets), grades)) = page::text(ORB_LIST).zip(effects).zip(targets).zip(grades) else {
        log::warn(&format!("offline: {ORB_LIST}, {ORB_GRADES} or the orb texts could not be read from the game; talent orbs are shown as {ORB}"));
        return Vec::new();
    };

    orbs(&list)
        .iter()
        .map(|orb| {
            let template = effects.get(orb.effect?).filter(|template| !template.is_empty())?;
            let grade = orb.grade.and_then(|grade| grades.get(grade)).filter(|grade| !grade.is_empty());
            let target = orb.target.and_then(|target| targets.get(target)).filter(|target| !target.is_empty());
            let mut name = String::new();
            let mut rest = template.as_str();
            for part in [grade, target] {
                let Some((head, tail)) = rest.split_once(SLOT) else {
                    break;
                };
                name.push_str(head);
                name.push_str(part?);
                rest = tail;
            }
            name.push_str(rest);
            Some(name)
        })
        .collect()
}

fn column(text: &str, separator: char, index: usize) -> Vec<String> {
    text.lines().filter(|line| !line.trim_start().starts_with("//")).map(|line| line.split(separator).nth(index).unwrap_or("").trim().to_string()).collect()
}

fn orbs(list: &str) -> Vec<Orb> {
    let field = |body: &str, key: &str| -> Option<usize> {
        body.split_once(&format!("\"{key}\""))?.1.trim_start().strip_prefix(':')?.trim_start().split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
    };
    let Some((_, entries)) = list.split_once("\"ID\"") else {
        return Vec::new();
    };
    entries.split('{').skip(1).map(|body| body.split('}').next().unwrap_or("")).map(|body| Orb { grade: field(body, "gradeID"), effect: field(body, "content"), target: field(body, "attribute") }).collect()
}

fn grouped(amount: u32) -> String {
    let digits = amount.to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn item_names(lang: &str) -> Vec<String> {
    if let Ok(known) = ITEM_NAMES.lock()
        && let Some((_, names)) = known.iter().find(|(known, _)| known == lang)
    {
        return names.clone();
    }

    let names: Vec<String> = page::localized(lang, |lang| format!("GatyaitemName_{lang}.csv")).or_else(|| page::text("GatyaitemName.csv")).map(|text| text.lines().map(|line| line.split('|').next().unwrap_or("").trim().to_string()).collect()).unwrap_or_default();
    if let Ok(mut known) = ITEM_NAMES.lock() {
        known.push((lang.to_string(), names.clone()));
    }
    names
}

fn load_drop_units() -> Vec<(u32, u32)> {
    let Some(text) = page::text("drop_chara.csv") else {
        log::warn("offline: drop_chara.csv could not be read from the game; unit drops are named by item number");
        return Vec::new();
    };
    text.lines()
        .filter_map(|line| {
            let mut cells = line.split(',').map(str::trim);
            let item: u32 = cells.next()?.parse().ok()?;
            let unit: u32 = cells.nth(1)?.parse().ok()?;
            Some((item, unit))
        })
        .collect()
}

fn enemies(file: &str) -> Vec<u32> {
    let Some(text) = page::text(file) else {
        return Vec::new();
    };
    let mut seen = Vec::new();
    for line in text.lines().map(|line| line.split("//").next().unwrap_or("").trim()).filter(|line| !line.is_empty()).skip(2) {
        if let Some(id) = line.split(',').next().and_then(|cell| cell.trim().parse::<u32>().ok())
            && id >= ENEMY_SHIFT
            && id - ENEMY_SHIFT != UNLISTED_ENEMY
            && !seen.contains(&(id - ENEMY_SHIFT))
        {
            seen.push(id - ENEMY_SHIFT);
        }
    }
    seen
}
