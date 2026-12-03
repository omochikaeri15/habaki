use std::{
    fmt::Write as _,
    sync::{Mutex, OnceLock},
};

use proxy::log;

use super::{catalog, packs};

const PAGES: &str = "https://ponosgames.com/information/appli/battlecats/gacha/";
const RARITY_COLUMN: usize = 13;
const SET_TABLE: &str = "GatyaDataSetR1.csv";
const UNIT_TABLE: &str = "unitbuy.csv";
const LEGEND: i32 = 5;
const UBER: i32 = 4;
const SUPER: i32 = 3;
const RARE: i32 = 2;
const STYLE: &str = "*{margin:0;padding:0;box-sizing:border-box}html,body{height:100%}body{font-family:sans-serif;line-height:1.5em;font-size:12px;text-align:center;background:#8a8378}img{border:none;max-width:100%;height:auto;vertical-align:bottom}table{border-collapse:collapse;border-spacing:0;font-size:1em;width:100%}ul{list-style:none}h2{font-size:140%;font-weight:bold;color:#fff;padding:7px 10px;background:#000}article{text-align:left;margin:0 auto;max-width:640px}.block{padding:10px;position:relative;background:#fff}article .banner{background:#fff;padding:10px 10px 0}.rate_box{text-align:center;width:100%;max-width:500px;border:solid #999 1px;margin:20px auto}.rate_box th{padding:4px;vertical-align:top;background:#000;color:#fff;font-weight:bold}.rate_box td{padding:4px;border-right:solid #999 1px;border-top:solid #999 1px;vertical-align:top}.rate_box .rate_txt01{width:32%;color:#222}.rate_box .rate01 .rate_txt01{background:#fd9}.rate_box .rate02 .rate_txt01{background:#fe9}.rate_box .rate03 .rate_txt01{background:#eee}.rate_box .rate04 .rate_txt01{background:#cef}.chara_ttl04{background:#cef;font-weight:bold;padding:5px;margin:0 0 5px}.chara_ttl01{background:#fb4;font-weight:bold;padding:5px;margin:0 0 5px}.chara_ttl02{background:#fd5;font-weight:bold;padding:5px;margin:0 0 5px}.chara_ttl03{background:#ddd;font-weight:bold;padding:5px;margin:0 0 5px}.chara_block01{overflow:hidden;width:100%;min-width:270px;background:#f0e6b7;position:relative;margin:0 0 5px}.chara_block01 .half_line{width:10px;height:100%;position:absolute;top:0;left:50%;margin:0 0 0 -5px;background:#f0e6b7;z-index:10}.chara_box01 tr{display:block;overflow:hidden}.chara_box01 .txt01{width:50%;display:block;float:left}.chara_box01 .txt01 p{background:#000;color:#fff;padding:3px 5px;margin:5px}.chara_box01 .txt02{width:50%;display:block;float:left}.chara_box01 .txt02 p{margin:0 5px}.chara_box01 .pict{width:35.5%;display:block;float:left;text-align:center}.chara_box01 .pict p{text-align:center}.chara_box01 .name{width:64.5%;display:block;float:left}.icon{display:block;overflow:hidden;aspect-ratio:110/85;width:100%}.icon img{display:block;width:116.364%;max-width:none;margin:-19.091% 0 0 -8.182%}.chara_box01 .txt02 .name p{background:#ffe9bb;padding:2px 4px;border:solid 2px #fff;margin-left:0}.chara_box01 .txt02 .name .t02{background:#fff;border-top:none}.chara_box01 .dsp{background:#fffcf0;border:solid 5px #f0e6b7}.chara_box01 .txt03{width:50%;display:block;float:left}.chara_box01 .txt03 .t01{padding:5px 15px 5px 5px}.chara_box01 .txt03 .t02{padding:5px 5px 5px 15px}.apc_chara01 ul{overflow:hidden;margin:0 -3px}.apc_chara01 li{float:left;width:12.5%;padding:3px;text-align:center}.apc_chara01 .apc_name{border:solid 1px #bbb;margin:3px 0;padding:5px}.fs76{font-size:76%}";
const SCRIPT: &str = "function setProbability(list){var e=document.getElementById('probability');if(!e||list.length!=5)return;var rows=[['rate01','Uber Super Rare',list[3]],['rate02','Super Rare',list[2]],['rate03','Rare',list[1]]];if(list[4]>0)rows.push(['rate04','??? Rare',list[4]]);var s='<table class=\"rate_box\"><tr class=\"rate_ttl\"><th colspan=\"2\"><p>Drop rate by rarity</p></th></tr>';for(var i=0;i<rows.length;i++)s+='<tr class=\"'+rows[i][0]+'\"><td class=\"rate_txt01\"><p>'+rows[i][1]+'</p></td><td><p>'+(rows[i][2]/100)+'\u{ff05}</p></td></tr>';e.innerHTML=s+'</table>'}";

struct Unit {
    id: u32,
    rarity: i32,
    forms: Vec<(String, String)>,
}

static RARITIES: OnceLock<Vec<i32>> = OnceLock::new();
static SETS: OnceLock<Vec<Vec<u32>>> = OnceLock::new();
static UNITS: Mutex<Vec<(u32, Vec<(String, String)>)>> = Mutex::new(Vec::new());
static PICTURES: Mutex<Vec<(String, Option<String>)>> = Mutex::new(Vec::new());

pub(crate) fn page(url: &str) -> Option<String> {
    let rest = url.strip_prefix(PAGES)?;
    let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
    let mut parts = path.split('/');
    let kind = parts.next()?;
    let lang = parts.next()?;
    let file = parts.next()?;
    let set: u32 = file.strip_prefix('R')?.strip_suffix(".html")?.parse().ok()?;
    let asked: Vec<u32> = query.split('&').find_map(|pair| pair.strip_prefix("chara=")).map(|list| list.split(',').filter_map(|id| id.parse().ok()).collect()).unwrap_or_default();

    let pool = SETS.get_or_init(load_sets).get(set as usize).filter(|pool| !pool.is_empty()).cloned().unwrap_or(asked);
    let rarities = RARITIES.get_or_init(load_rarities);
    let rates = catalog::catalog().banners.iter().find(|banner| banner.set == set || banner.alternate == Some(set)).map(|banner| banner.rates);
    let units: Vec<Unit> = pool.iter().map(|&id| Unit { id, rarity: rarities.get(id as usize).copied().unwrap_or(-1), forms: forms(id, lang) }).collect();

    let mut html = String::new();
    let _ = write!(html, "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0, maximum-scale=1.0, user-scalable=0\"><style>{STYLE}</style><script>{SCRIPT}</script></head><body><article><h2>{}</h2>", title(kind));
    if let Some(banner) = picture(&format!("gatya_bnr{set}.png")) {
        let _ = write!(html, "<p class=\"banner\"><img src=\"{banner}\" width=\"100%\"></p>");
    }
    let _ = write!(html, "<div class=\"block\"><p><span id=\"probability\"></span></p>");
    if let Some(rates) = rates {
        let _ = write!(html, "<script>setProbability([{},{},{},{},{}])</script>", rates[0], rates[1], rates[2], rates[3], rates[4]);
    }

    let detailed = [(UBER, "▼Uber Super Rare", "chara_ttl01", ""), (LEGEND, "▼Legend Rare Units", "chara_ttl04", "")];
    for (rarity, label, class, extra) in detailed {
        let members: Vec<&Unit> = units.iter().filter(|unit| unit.rarity == rarity).collect();
        if members.is_empty() {
            continue;
        }
        let _ = write!(html, "<p class=\"{class}\"><span>{label}</span></p>");
        for unit in members {
            let _ = write!(html, "<div class=\"chara_block01{extra}\"><div class=\"chara_box01\"><table><tr><td class=\"txt01\"><p>Base Form</p></td><td class=\"txt01\"><p>Evolved Form</p></td></tr><tr>");
            for form in 0..2 {
                let (name, _) = unit.forms.get(form).cloned().unwrap_or_default();
                let icon = format!("uni{:03}_{}00.png", unit.id, if form == 0 { 'f' } else { 'c' });
                let picture = picture(&icon).map(|data| format!("<span class=\"icon\"><img src=\"{data}\" alt=\"\"></span>")).unwrap_or_default();
                let _ = write!(html, "<td class=\"txt02\"><div class=\"pict\"><p>{picture}</p></div><div class=\"name\"><p class=\"t01\">Unit</p><p class=\"t02\">{}</p></div></td>", escape(&name));
            }
            let _ = write!(html, "</tr><tr class=\"dsp\">");
            for form in 0..2 {
                let (_, description) = unit.forms.get(form).cloned().unwrap_or_default();
                let _ = write!(html, "<td class=\"txt03\"><p class=\"t0{}\">{}</p></td>", form + 1, description);
            }
            let _ = write!(html, "</tr></table></div><div class=\"half_line\"></div></div>");
        }
        let _ = write!(html, "<br>");
    }

    let listed = [(SUPER, "▼Super Rare", "chara_ttl02"), (RARE, "▼Rare", "chara_ttl03")];
    for (rarity, label, class) in listed {
        let members: Vec<&Unit> = units.iter().filter(|unit| unit.rarity == rarity).collect();
        if members.is_empty() {
            continue;
        }
        let _ = write!(html, "<p class=\"{class}\"><span>{label}</span></p><div class=\"apc_chara01\"><ul>");
        for unit in &members {
            if let Some(data) = picture(&format!("uni{:03}_f00.png", unit.id)) {
                let _ = write!(html, "<li><span class=\"icon\"><img src=\"{data}\"></span></li>");
            }
        }
        let names: Vec<String> = members.iter().map(|unit| escape(&unit.forms.first().map(|(name, _)| name.as_str()).unwrap_or(""))).collect();
        let _ = write!(html, "</ul><p class=\"apc_name\">{}</p></div><br>", names.join(", "));
    }

    let _ = write!(html, "<p><span class=\"fs76\">※ Units not listed above will not be received from draws from this set.</span></p></div></article></body></html>");

    log::info(&format!("offline: gacha page for set {set} built with {} units, {} bytes", units.len(), html.len()));
    Some(format!("data:text/html;base64,{}", base64(html.as_bytes())))
}

fn picture(file: &str) -> Option<String> {
    if let Ok(pictures) = PICTURES.lock()
        && let Some((_, data)) = pictures.iter().find(|(known, _)| known == file)
    {
        return data.clone();
    }

    let data = packs::read(file).map(|bytes| format!("data:image/png;base64,{}", base64(&bytes)));
    if let Ok(mut pictures) = PICTURES.lock() {
        pictures.push((file.to_string(), data.clone()));
    }
    data
}

fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let word = chunk.iter().enumerate().fold(0u32, |word, (i, &byte)| word | u32::from(byte) << (16 - 8 * i));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(TABLE[((word >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

fn title(kind: &str) -> &'static str {
    match kind {
        "rare" => "Rare Capsule",
        "event" => "Event Capsule",
        _ => "Capsule",
    }
}

fn load_rarities() -> Vec<i32> {
    let Some(bytes) = packs::read(UNIT_TABLE) else {
        log::warn("offline: unitbuy.csv could not be read from the game; the gacha page has no rarities");
        return Vec::new();
    };
    String::from_utf8_lossy(&bytes).lines().map(|line| line.split(',').nth(RARITY_COLUMN).and_then(|cell| cell.trim().parse().ok()).unwrap_or(-1)).collect()
}

fn load_sets() -> Vec<Vec<u32>> {
    let Some(bytes) = packs::read(SET_TABLE) else {
        log::warn("offline: the gacha set table could not be read from the game; pages list only the units the game names");
        return Vec::new();
    };
    String::from_utf8_lossy(&bytes).lines().map(|line| line.split(',').map_while(|cell| cell.trim().parse::<i32>().ok()).take_while(|id| *id >= 0).map(|id| id as u32).collect()).collect()
}

fn forms(id: u32, lang: &str) -> Vec<(String, String)> {
    if let Ok(units) = UNITS.lock()
        && let Some((_, forms)) = units.iter().find(|(known, _)| *known == id)
    {
        return forms.clone();
    }

    let text = [lang, "en"].iter().find_map(|lang| packs::read(&format!("Unit_Explanation{}_{lang}.csv", id + 1))).map(|bytes| String::from_utf8_lossy(&bytes).into_owned()).unwrap_or_default();
    let mut forms: Vec<(String, String)> = text
        .lines()
        .take(2)
        .map(|line| {
            let mut cells = line.split('|').map(str::trim);
            let name = cells.next().unwrap_or("").to_string();
            let description = cells.filter(|cell| !cell.is_empty()).map(escape).collect::<Vec<String>>().join("<br>");
            (name, description)
        })
        .collect();
    if forms.is_empty() {
        forms.push((format!("Cat {id}"), String::new()));
    }

    if let Ok(mut units) = UNITS.lock() {
        units.push((id, forms.clone()));
    }
    forms
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}
