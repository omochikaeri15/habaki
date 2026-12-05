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
const ITEM_TABLE: &str = "Gatyaitembuy.csv";
const ITEM_ROWS: usize = 275;
const STAGE_ITEM: usize = 3;
const ITEM_CATEGORY: usize = 6;
const ITEM_INDEX: usize = 7;
const CATAMINS: u32 = 6;
const PAID_IN_ITEMS: usize = 6;
const MAP_OPTIONS: &str = "Map_option.csv";
const STARS: usize = 1;
const DIFFICULTY: &str = "difficulty_level.tsv";
const SLOT: &str = "%@";
const ENEMY_SHIFT: u32 = 2;
const UNLISTED_ENEMY: u32 = 21;
const DROPS_FROM: usize = 5;
const RULE: usize = 8;
const TIMED_END: usize = 15;
const PICK_ONE_ONCE: i32 = -3;
const PICK_ONE_AGAIN: i32 = -4;
const ONCE_RULES: [i32; 2] = [1, 2];
const GUARANTEED: u32 = 100;
const PER_KIND: u32 = 1000;
const LINKS: usize = 16;
const OLD: &str = " (旧)";
const TERMINATOR: &str = "＠";
const NOTHING: &str = "Nothing here...";
const NOTE: &str = "※Only one reward may be acquired per Battle.<br>";
const UNKNOWN: &str = "icon_hatena.png";
const RADAR: &str = "gatyaitemD_01_f.png";
const SHEET: &str = "img031";
const BADGE: &str = "display:inline-block;width:90px;height:20px;background-position:-86px -229px;vertical-align:middle;zoom:.7;margin:0 0 0 4px";
const MEDAL: &str = "display:inline-block;width:49px;height:73px;background-position:-433px -137px;vertical-align:middle;zoom:.5;margin:0 4px 0 0";
const STYLE: &str = "#level_star,#clear_flag{display:none!important}*{margin:0;padding:0}html,body{height:100%}body{font-family:sans-serif;line-height:1.8;font-size:10px;text-align:center;background:#000}img{border:none;max-width:100%;height:auto;vertical-align:middle}table{border-collapse:collapse;border-spacing:0;font-size:1em}table th{font-weight:normal;vertical-align:top}ul{list-style:none}article{text-align:left;margin:0 auto;min-height:100%;background:#fff;max-width:640px}article .block{margin:0 10px 5px 10px;position:relative;background:#fff}h2{font-size:140%;font-weight:bold;color:#fff;padding:7px 10px;background:linear-gradient(to bottom,#383838 0%,#191919 26%,#000 51%,#191919 83%,#1e1e1e 100%)}.all{text-align:right;padding:5px 10px 0 10px}.name{padding:5px 0 3px 0}.stage{background:#09a1fc;color:#fff;border-radius:5px;padding:2px 5px;margin:0 5px 0 0}.ex{background:#c40098;color:#fff;border-radius:5px;padding:2px 7px}.exstage_block{margin:0 0 10px 0}.drop{background:#019e1b;color:#fff;border-radius:5px;padding:2px 5px;margin:0 5px 0 0;white-space:nowrap}.nodrop{background:#f62929;color:#fff;border-radius:5px;padding:2px 5px;margin:0 5px 0 0;white-space:nowrap}.clear{background:#f0a000;color:#fff;border-radius:5px;padding:2px 6px;margin:0 0 0 6px;font-size:70%;vertical-align:middle}.nocont{background:#555;color:#fff;border-radius:5px;padding:2px 5px;margin:0 0 0 4px;font-size:90%}.sheet{background-repeat:no-repeat}.chest{display:inline-block;overflow:hidden;width:26px;aspect-ratio:76/67;vertical-align:middle;margin:0 3px 0 0}.chest img{display:block;width:168.421%;max-width:none;margin:-39.474% 0 0 -34.211%}.reward{float:right;margin:4px 0 0 0}.star{color:#f0c000;font-size:90%}.star.off{color:#999}.table_style{clear:both;text-align:center;width:100%;border:solid #ccc 1px;margin:0 auto}.table_style th{text-align:left;padding:4px;background:#f1f1f1;border-right:solid #ccc 1px;border-bottom:solid #ccc 1px;vertical-align:top;width:20%}.table_style td{text-align:left;padding:4px;border-right:solid #ccc 1px;border-bottom:solid #ccc 1px}.table_style td div img{width:32px;margin:1px}.desc{background:#fff;color:#000;margin:5px;padding:0 5px}";
const SCRIPT_HEAD: &str = "function setCurrentStageIndex(index){for(var i=0;i<=index;i++){var e=document.getElementById('stage'+i+'_block');if(e!=undefined){e.style.display='block'}}if(index>=100){var s=document.getElementById('level_star');if(s!=undefined){var str='';for(var i=0;i<";
const SCRIPT_TAIL: &str = ";i++){str+=i<parseInt(index/100)?'<span class=\"star on\">\u{2605}</span>':'<span class=\"star off\">\u{2606}</span>'}s.innerHTML=str}}}function setData(key,value){var k=document.getElementById(key+'_key');var v=document.getElementById(key+'_value');if(k!=undefined&&v!=undefined){k.style.display='inline';v.style.display='inline';v.innerHTML=value}}function enableData(id){var e=document.getElementById(id);if(e!=undefined){e.style.display=''}}";

#[derive(Clone, Copy)]
enum Cost {
    Energy,
    Items,
    Catamins,
}

struct Family {
    letter: &'static str,
    data: &'static str,
    names: &'static str,
    stages: &'static str,
    base: u32,
    cost: Cost,
    count: bool,
}

const FAMILIES: &[Family] = &[
    Family { letter: "N", data: "N", names: "RN", stages: "RN", base: 0, cost: Cost::Energy, count: true },
    Family { letter: "S", data: "S", names: "RS", stages: "RS", base: 1, cost: Cost::Energy, count: true },
    Family { letter: "C", data: "C", names: "RC", stages: "RC", base: 2, cost: Cost::Energy, count: true },
    Family { letter: "T", data: "T", names: "RT", stages: "RT", base: 6, cost: Cost::Energy, count: true },
    Family { letter: "V", data: "V", names: "RV", stages: "RV", base: 7, cost: Cost::Energy, count: true },
    Family { letter: "R", data: "R", names: "RR", stages: "RR", base: 11, cost: Cost::Energy, count: true },
    Family { letter: "M", data: "M", names: "RM", stages: "RM", base: 12, cost: Cost::Energy, count: true },
    Family { letter: "NA", data: "NA", names: "RNA", stages: "RNA", base: 13, cost: Cost::Energy, count: true },
    Family { letter: "B", data: "B", names: "RB", stages: "RB", base: 14, cost: Cost::Catamins, count: true },
    Family { letter: "D", data: "D", names: "RD", stages: "RD", base: 16, cost: Cost::Energy, count: true },
    Family { letter: "A", data: "A", names: "RA", stages: "RA", base: 24, cost: Cost::Energy, count: true },
    Family { letter: "H", data: "H", names: "RH", stages: "RH", base: 25, cost: Cost::Energy, count: true },
    Family { letter: "CA", data: "CA", names: "RCA", stages: "RCA", base: 27, cost: Cost::Energy, count: true },
    Family { letter: "DM", data: "DM", names: "DM", stages: "DM", base: 30, cost: Cost::Energy, count: true },
    Family { letter: "Q", data: "Q", names: "RQ", stages: "RQ", base: 31, cost: Cost::Energy, count: false },
    Family { letter: "L", data: "L", names: "L", stages: "L", base: 33, cost: Cost::Energy, count: true },
    Family { letter: "ND", data: "ND", names: "RND", stages: "RND", base: 34, cost: Cost::Energy, count: true },
    Family { letter: "SR", data: "SR", names: "RSR", stages: "RSR", base: 36, cost: Cost::Energy, count: true },
    Family { letter: "G", data: "G", names: "G", stages: "G", base: 37, cost: Cost::Energy, count: true },
];

const CONTINUATIONS: Family = Family { letter: "EX", data: "RE", names: "RE", stages: "EX", base: 4, cost: Cost::Energy, count: false };

struct Drop {
    chance: u32,
    item: u32,
    amount: u32,
}

enum Rewards {
    Nothing,
    Treasure { rule: i32, drops: Vec<Drop> },
    Timed { drop: Option<Drop> },
}

struct Row {
    cost: u32,
    rewards: Rewards,
}

#[derive(Clone, Copy, Default)]
enum Next {
    #[default]
    End,
    Stage(u32, usize),
    Lottery,
}

#[derive(Default)]
struct Battle {
    no_continues: bool,
    next: Next,
    enemies: Vec<u32>,
}

struct Block {
    name: String,
    cost: Option<u32>,
    difficulty: Option<u32>,
    rewards: Rewards,
    battle: Battle,
    ex: bool,
    continued: bool,
}

struct Map<'a> {
    lang: &'a str,
    family: &'static Family,
    cost: Cost,
    title: String,
    stars: u32,
    count: usize,
    blocks: Vec<Block>,
    items: Vec<String>,
    orbs: OnceCell<Vec<Option<String>>>,
}

impl Map<'_> {
    fn item(&self, id: u32) -> &str {
        self.name(item_row(id))
    }

    fn name(&self, row: Option<usize>) -> &str {
        row.and_then(|row| self.items.get(row)).map_or("", String::as_str)
    }
}

struct Item {
    drop: Option<u32>,
    category: Option<u32>,
    index: Option<u32>,
}

struct Orb {
    grade: Option<usize>,
    effect: Option<usize>,
    target: Option<usize>,
}

static ITEM_NAMES: Mutex<Vec<(String, Vec<String>)>> = Mutex::new(Vec::new());
static ITEMS: OnceLock<Vec<Item>> = OnceLock::new();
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

    let data = page::text(&format!("MapStageData{}_{map:03}.csv", family.data))?;
    let cost = match family.cost {
        Cost::Energy if paid_in_items(&data) => Cost::Items,
        cost => cost,
    };
    let rows = load_rows(&data);
    let title = page::localized(lang, |lang| format!("Map_Name_{lang}.csv"))
        .or_else(|| page::text("Map_Name.csv"))
        .and_then(|text| text.lines().find_map(|line| line.split_once('|').filter(|(id, _)| id.trim() == global.to_string()).map(|(_, name)| name.trim().strip_suffix(OLD).unwrap_or(name.trim()).to_string())))
        .unwrap_or_else(|| format!("{letter}{map:03}"));
    if title.starts_with(letter) && title.len() == letter.len() + 3 {
        log::warn(&format!("offline: no map name for {global} in Map_Name_{lang}.csv; the page is titled {title}"));
    }
    let difficulty = page::text(DIFFICULTY);
    let levels = difficulty_of(difficulty.as_deref(), global);
    let ex_names: OnceCell<Option<String>> = OnceCell::new();
    let count = rows.len();
    let mut names = stage_names(page::localized(lang, |lang| format!("StageName_{}_{lang}.csv", family.names)).as_deref(), map).into_iter();
    let mut blocks = Vec::new();
    for (i, row) in rows.into_iter().enumerate() {
        let battle = battle(&format!("stage{}{map:03}_{i:02}.csv", family.stages)).unwrap_or_default();
        let links = chain(battle.next);
        blocks.push(Block { name: names.next().unwrap_or_default(), cost: Some(row.cost), difficulty: levels.get(i).copied(), rewards: row.rewards, battle, ex: false, continued: !links.is_empty() });
        let last = links.len();
        for (j, (ex_map, stage, battle)) in links.into_iter().enumerate() {
            let rewards = page::text(&format!("MapStageData{}_{ex_map:03}.csv", CONTINUATIONS.data)).and_then(|text| load_rows(&text).into_iter().nth(stage)).map_or(Rewards::Nothing, |row| row.rewards);
            let name = stage_names(ex_names.get_or_init(|| page::localized(lang, |lang| format!("StageName_{}_{lang}.csv", CONTINUATIONS.names))).as_deref(), ex_map).into_iter().nth(stage).unwrap_or_default();
            let level = difficulty_of(difficulty.as_deref(), CONTINUATIONS.base * 1000 + ex_map).get(stage).copied();
            blocks.push(Block { name, cost: None, difficulty: level, rewards, battle, ex: true, continued: j + 1 < last });
        }
    }

    let what = format!("stage page {letter}{map:03} built with {count} stages and {} continuations", blocks.len() - count);
    let content = Map { lang, family, cost, title, stars: stars(global), count, blocks, items: item_names(lang), orbs: OnceCell::new() };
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
    let level = if map.stars > 1 { "<span id=\"level_star\"></span>" } else { "" };
    let variants = [String::new(), format!("_{lang}"), "_en".to_string()];

    let mut html = String::new();
    let _ = write!(html, "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0, maximum-scale=1.0, user-scalable=0\"><style>{STYLE}{backdrop}{}</style><script>{SCRIPT_HEAD}{}{SCRIPT_TAIL}{}</script></head><body><article>", icons.style(), map.stars, icons.script());
    let _ = write!(html, "<h2>{}{level}<span id=\"clear_flag\" style=\"display:none;\"><span class=\"clear\">CLEAR</span></span></h2>", escape(&map.title));
    if map.family.count {
        let _ = write!(html, "<p class=\"all\">Total Stages: {}</p>", map.count);
    }

    let mut group = false;
    for (id, block) in map.blocks.iter().enumerate() {
        if !block.ex {
            if group {
                html.push_str("</div>");
            }
            group = block.continued;
            if group {
                html.push_str("<div class=\"exstage_block\">");
            }
        }
        let name = escape(&block.name);
        let reward = if matches!(block.rewards, Rewards::Timed { .. }) { format!("<p class=\"reward\">{medal}</p>") } else { String::new() };
        let ex = if block.ex { "<span class=\"ex\">EX</span> " } else { "" };
        let stop = if block.battle.no_continues { format!("<span id=\"stage{id}_no_continue\" style=\"display:none;\">{badge}</span>") } else { String::new() };
        let _ = write!(html, "<div id=\"stage{id}_block\" class=\"block\" style=\"display:none;\">{reward}<div><p class=\"name\">{ex}<span class=\"stage\">{name}</span>{stop}</p></div><table class=\"table_style\">");
        if let Some(cost) = block.cost {
            let (label, value) = cost_row(map, cost);
            let _ = write!(html, "<tr><th>{label}</th><td>{value}</td></tr>");
        }
        if let Some(stars) = block.difficulty {
            let _ = write!(html, "<tr><th>Difficulty</th><td>★{stars}</td></tr>");
        }
        let _ = write!(html, "<tr><th>Drop Rewards</th><td>{}</td></tr>", rewards(id, &block.rewards, map, &radar));

        let unknown = icons.img(UNKNOWN, " width=32").unwrap_or_else(|| "<span class=\"nodrop\">?</span>".to_string());
        let faces: Vec<String> = block.battle.enemies.iter().filter_map(|id| variants.iter().find_map(|variant| icons.img(&format!("enemy_icon_{id:03}{variant}.png"), " width=32"))).collect();
        let hidden: String = faces.iter().map(|_| unknown.as_str()).collect();
        let known: String = faces.concat();
        let _ = write!(html, "<tr id='stage{id}_enemy_list' style='display: none;'><th>Enemies Appearing</th><td><div id='stage{id}_enemy_list_1' style='display: none;'>{known}</div><div id='stage{id}_enemy_list_0' style='display: none;'>{hidden}</div></td></tr></table>");
        if block.continued {
            let _ = write!(html, "<div class=\"desc\"><ul><li>※ After clearing the {name} stage, there is a chance that a continuation stage will become available.<br>※ Items besides Speed Ups will not be carried over into the {name} Continuation Stage.</li></ul></div>");
        }
        html.push_str("</div>");
    }
    if group {
        html.push_str("</div>");
    }

    let _ = write!(html, "<div class=\"desc\"><ul><li>※If the {radar} mark appears next to a stage's listed reward, a Treasure Radar may be used for a 100% chance to receive it upon Stage Clear.</li><li>※If the {medal} mark indicates that Timed Score rewards are available.</li><li>※The likeliness of receiving a given reward increases as follows: Extremely small &lt; Rare &lt; Unlikely &lt; Likely &lt; Guaranteed.</li><li>※Drop reward info shown is for Level 1 stages.</li></ul></div></article></body></html>");
    html
}

fn cost_row(map: &Map, cost: u32) -> (&'static str, String) {
    let (kind, amount) = (cost / PER_KIND, cost % PER_KIND);
    let (label, row) = match map.cost {
        Cost::Energy => return ("Energy", cost.to_string()),
        Cost::Items => ("Required Items", item_row(kind)),
        Cost::Catamins => ("Required Catamins", catamin_row(kind)),
    };
    row.map_or_else(|| ("Energy", amount.to_string()), |row| (label, format!("{}\u{3000}{amount}", escape(map.name(Some(row))))))
}

fn item_row(id: u32) -> Option<usize> {
    let table = ITEMS.get_or_init(load_items);
    if table.is_empty() { Some(id as usize) } else { table.iter().position(|item| item.drop == Some(id)) }
}

fn catamin_row(grade: u32) -> Option<usize> {
    ITEMS.get_or_init(load_items).iter().position(|item| item.category == Some(CATAMINS) && item.index == Some(grade))
}

fn paid_in_items(text: &str) -> bool {
    text.lines()
        .map(|line| line.split("//").next().unwrap_or("").trim())
        .find(|line| !line.is_empty())
        .and_then(|header| header.split(',').nth(PAID_IN_ITEMS))
        .and_then(|cell| cell.trim().parse::<i64>().ok())
        .is_some_and(|flag| flag != 0)
}

fn load_rows(text: &str) -> Vec<Row> {
    let lines = text.lines().map(|line| line.split("//").next().unwrap_or("").trim()).filter(|line| !line.is_empty()).skip(2);
    let mut rows = Vec::new();
    for line in lines {
        let cells: Vec<i64> = line.split(',').map(str::trim).filter(|cell| !cell.is_empty()).filter_map(|cell| cell.parse().ok()).collect();
        if cells.first() == Some(&-1) && cells.len() == 1 {
            break;
        }
        if cells.len() < 2 {
            continue;
        }
        rows.push(Row { cost: u32::try_from(cells[0]).unwrap_or(0), rewards: rewards_of(&cells) });
    }
    rows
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
        return Rewards::Timed { drop: Some(first).filter(|drop| drop.chance > 0 && drop.item != u32::MAX) };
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

fn rewards(id: usize, rewards: &Rewards, map: &Map, radar: &str) -> String {
    match rewards {
        Rewards::Nothing | Rewards::Timed { drop: None } => NOTHING.to_string(),
        Rewards::Treasure { rule, drops } if *rule == PICK_ONE_ONCE || *rule == PICK_ONE_AGAIN => {
            let flags = if *rule == PICK_ONE_ONCE { format!("(Once){}", acquired(id)) } else { "(Unlimited)".to_string() };
            let mut out = format!("Receive one of the Item Rewards below :{flags}<br>");
            for prize in drops.iter().filter_map(|drop| prize(drop, map)) {
                let _ = write!(out, "・{prize}<br>");
            }
            out
        }
        Rewards::Treasure { rule, drops } => {
            let shown: Vec<(&Drop, String)> = drops.iter().enumerate().filter_map(|(tier, drop)| line(id, tier, drop, tier == 0 && ONCE_RULES.contains(rule), map, radar).map(|line| (drop, line))).collect();
            if shown.is_empty() {
                return NOTHING.to_string();
            }
            let mut out: String = shown.iter().map(|(_, line)| line.as_str()).collect();
            if shown.len() > 1 && *rule >= 0 {
                out.push_str(NOTE);
            }
            if let [(first, _), (second, _)] = shown.as_slice()
                && drops.len() == 2
                && second.chance >= GUARANTEED
                && let Some((before, after)) = prize(first, map).zip(prize(second, map))
            {
                let _ = write!(out, "※If {before} has been acquired, {after} may not be acquired.<br>");
            }
            out
        }
        Rewards::Timed { drop: Some(drop) } => line(id, 0, drop, false, map, radar).unwrap_or_else(|| NOTHING.to_string()),
    }
}

fn line(id: usize, tier: usize, drop: &Drop, once: bool, map: &Map, radar: &str) -> Option<String> {
    if drop.chance == 0 {
        return None;
    }
    let prize = prize(drop, map)?;
    let mark = if tier == 0 && drop.chance < GUARANTEED { radar } else { "" };
    let (verb, flags) = if (TRUE_FORMS..ORBS).contains(&drop.item) {
        ("unlock", format!(" (Only Once){}", acquired(id)))
    } else if once || (UNITS..TRUE_FORMS).contains(&drop.item) {
        ("pick up", format!("(Once){}", acquired(id)))
    } else {
        ("pick up", "(Unlimited)".to_string())
    };
    Some(format!("{mark}{} chance to {verb} {prize}{flags}<br>", likelihood(drop.chance)))
}

fn acquired(id: usize) -> String {
    format!("<span class=\"nodrop\" id=\"stage{id}_get_item_0\" style=\"display:none;\">Available</span><span class=\"drop\" id=\"stage{id}_get_item_1\" style=\"display:none;\">Acquired!</span>")
}

fn likelihood(chance: u32) -> &'static str {
    match chance {
        GUARANTEED.. => "Guaranteed",
        30.. => "Likely",
        10.. => "Unlikely",
        2.. => "Rare",
        _ => "Extremely small",
    }
}

fn prize(drop: &Drop, map: &Map) -> Option<String> {
    let lang = map.lang;
    if drop.item >= ORBS {
        let name = map.orbs.get_or_init(|| orb_names(lang)).get((drop.item - ORBS) as usize).and_then(Option::as_deref).unwrap_or(ORB);
        return Some(if drop.amount > 0 { format!("{}×{}", escape(name), grouped(drop.amount)) } else { escape(name) });
    }
    if drop.item >= TRUE_FORMS {
        return Some(escape(&format!("{}'s True Form", unit_name(drop.item - TRUE_FORMS, lang).unwrap_or_default())));
    }
    if drop.item >= UNITS {
        let unit = if drop.item == CAT_PRINCESS.0 { CAT_PRINCESS.1 } else { DROP_UNITS.get_or_init(load_drop_units).iter().find(|(item, _)| *item == drop.item).map_or(drop.item - UNITS, |(_, unit)| *unit) };
        return unit_name(unit, lang).map(|name| escape(&name));
    }
    let name = escape(map.item(drop.item));
    let sign = if drop.item == XP || drop.item == WAR_FUNDS { '＋' } else { '×' };
    Some(format!("{name}{sign}{}", grouped(drop.amount)))
}

fn unit_name(unit: u32, lang: &str) -> Option<String> {
    page::localized(lang, |lang| format!("Unit_Explanation{}_{lang}.csv", unit + 1)).and_then(|text| text.lines().next().and_then(|line| line.split('|').next()).map(|name| name.trim().to_string())).filter(|name| !name.is_empty())
}

fn stage_names(text: Option<&str>, map: u32) -> Vec<String> {
    text.and_then(|text| text.lines().filter(|line| !line.trim().is_empty()).nth(map as usize))
        .map(|line| line.split('|').map(str::trim).take_while(|cell| *cell != TERMINATOR).map(str::to_string).collect())
        .unwrap_or_default()
}

fn difficulty_of(text: Option<&str>, global: u32) -> Vec<u32> {
    text.and_then(|text| text.lines().find(|line| line.split('\t').next().is_some_and(|id| id.trim() == global.to_string())))
        .map(|line| line.split('\t').skip(1).filter_map(|cell| cell.trim().split('.').next().and_then(|whole| whole.parse().ok())).collect())
        .unwrap_or_default()
}

fn stars(global: u32) -> u32 {
    page::text(MAP_OPTIONS)
        .and_then(|text| text.lines().find_map(|line| {
            let mut cells = line.split(',').map(str::trim);
            (cells.next()? == global.to_string()).then(|| cells.nth(STARS - 1)?.parse().ok())?
        }))
        .unwrap_or(1)
}

fn chain(mut next: Next) -> Vec<(u32, usize, Battle)> {
    let mut links = Vec::new();
    loop {
        match next {
            Next::End => return links,
            Next::Lottery => return Vec::new(),
            Next::Stage(map, stage) => {
                let Some(battle) = battle(&format!("stage{}{map:03}_{stage:02}.csv", CONTINUATIONS.stages)).filter(|_| links.len() < LINKS) else {
                    return Vec::new();
                };
                next = battle.next;
                links.push((map, stage, battle));
            }
        }
    }
}

fn battle(file: &str) -> Option<Battle> {
    let text = page::text(file)?;
    let mut lines = text.lines().map(|line| line.split("//").next().unwrap_or("").trim()).filter(|line| !line.is_empty());
    let castle: Vec<u32> = lines.next().unwrap_or("").split(',').map(|cell| cell.trim().parse().unwrap_or(0)).collect();
    let cell = |i: usize| castle.get(i).copied().unwrap_or(0);
    let next = match (cell(2), cell(4), cell(5)) {
        (0, _, _) => Next::End,
        (_, min, max) if min == max => Next::Stage(cell(3), min as usize),
        _ => Next::Lottery,
    };
    let mut enemies = Vec::new();
    for line in lines.skip(1) {
        if let Some(id) = line.split(',').next().and_then(|cell| cell.trim().parse::<u32>().ok())
            && id >= ENEMY_SHIFT
            && id - ENEMY_SHIFT != UNLISTED_ENEMY
            && !enemies.contains(&(id - ENEMY_SHIFT))
        {
            enemies.push(id - ENEMY_SHIFT);
        }
    }
    Some(Battle { no_continues: cell(1) == 1, next, enemies })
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

fn load_items() -> Vec<Item> {
    let Some(text) = page::text(ITEM_TABLE) else {
        log::warn(&format!("offline: {ITEM_TABLE} could not be read from the game; stage items are looked up by their own number and Catamins are left unnamed"));
        return Vec::new();
    };
    text.lines()
        .skip(1)
        .take(ITEM_ROWS)
        .map(|line| {
            let cell = |i: usize| line.split(',').nth(i).and_then(|cell| cell.trim().parse().ok());
            Item { drop: cell(STAGE_ITEM), category: cell(ITEM_CATEGORY), index: cell(ITEM_INDEX) }
        })
        .collect()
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
