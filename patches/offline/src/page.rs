use std::{fmt::Write as _, mem, sync::Mutex};

use proxy::{log, packs};

const LIMIT: usize = 2_000_000;
const BATCH: usize = 256 * 1024;
const HIDDEN: &str = "img[data-icon]{visibility:hidden}";
const RECEIVER: &str = "function setIcons(m){var l=document.querySelectorAll('[data-icon]');for(var i=0;i<l.length;i++){var e=l[i],d=m[e.getAttribute('data-icon')];if(d){if(e.tagName=='IMG')e.src=d;else e.style.backgroundImage='url('+d+')';e.removeAttribute('data-icon')}}}";

static PICTURES: Mutex<Vec<(String, Option<String>)>> = Mutex::new(Vec::new());

pub(super) struct Page {
    pub(super) url: String,
    pub(super) batches: Vec<String>,
}

pub(super) enum Picture {
    Inline(String),
    Deferred(usize),
}

pub(super) struct Icons {
    deferred: bool,
    unique: Vec<String>,
}

impl Icons {
    pub(super) fn picture(&mut self, file: &str) -> Option<Picture> {
        self.kept(picture(file, true)?)
    }

    pub(super) fn optional(&mut self, file: &str) -> Option<Picture> {
        self.kept(picture(file, false)?)
    }

    fn kept(&mut self, data: String) -> Option<Picture> {
        if !self.deferred {
            return Some(Picture::Inline(data));
        }
        let key = self.unique.iter().position(|known| *known == data).unwrap_or_else(|| {
            self.unique.push(data);
            self.unique.len() - 1
        });
        Some(Picture::Deferred(key))
    }

    pub(super) fn img(&mut self, file: &str, rest: &str) -> Option<String> {
        self.picture(file).map(|picture| match picture {
            Picture::Inline(data) => format!("<img src=\"{data}\"{rest}>"),
            Picture::Deferred(key) => format!("<img data-icon=\"{key}\"{rest}>"),
        })
    }

    pub(super) fn style(&self) -> &'static str {
        if self.deferred { HIDDEN } else { "" }
    }

    pub(super) fn script(&self) -> &'static str {
        if self.deferred { RECEIVER } else { "" }
    }
}

pub(super) fn build(what: &str, render: impl Fn(&mut Icons) -> String) -> Page {
    let html = render(&mut Icons { deferred: false, unique: Vec::new() });
    let whole = document(&html);
    if whole.len() <= LIMIT {
        log::info(&format!("offline: {what}, {} bytes, shown whole ({} characters)", html.len(), whole.len()));
        return Page { url: whole, batches: Vec::new() };
    }

    let mut icons = Icons { deferred: true, unique: Vec::new() };
    let html = render(&mut icons);
    let url = document(&html);
    let batches = batches(&icons.unique);
    log::info(&format!(
        "offline: {what}, {} characters whole, over {LIMIT}; shown without its pictures ({} bytes, {} characters), {} pictures follow in {} batches",
        whole.len(),
        html.len(),
        url.len(),
        icons.unique.len(),
        batches.len()
    ));
    if url.len() > LIMIT {
        log::warn(&format!("offline: {what} is still over {LIMIT} characters without its pictures; the view may stay empty"));
    }
    Page { url, batches }
}

fn batches(unique: &[String]) -> Vec<String> {
    let mut batches = Vec::new();
    let mut script = String::new();
    for (key, data) in unique.iter().enumerate() {
        if !script.is_empty() && script.len() + data.len() > BATCH {
            script.push_str("})");
            batches.push(mem::take(&mut script));
        }
        script.push_str(if script.is_empty() { "setIcons({" } else { "," });
        let _ = write!(script, "{key}:\"{data}\"");
    }
    if !script.is_empty() {
        script.push_str("})");
        batches.push(script);
    }
    batches
}

fn picture(file: &str, expected: bool) -> Option<String> {
    if let Ok(pictures) = PICTURES.lock()
        && let Some((_, data)) = pictures.iter().find(|(known, _)| known == file)
    {
        return data.clone();
    }

    let data = packs::read(file).map(|bytes| format!("data:image/png;base64,{}", base64(&bytes)));
    if data.is_none() && expected {
        log::warn(&format!("offline: {file} is not in the game's packs; the page goes without it"));
    }
    if let Ok(mut pictures) = PICTURES.lock() {
        pictures.push((file.to_string(), data.clone()));
    }
    data
}

pub(super) fn text(file: &str) -> Option<String> {
    packs::read(file).map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
}

pub(super) fn localized(lang: &str, name: impl Fn(&str) -> String) -> Option<String> {
    [lang, "en"].iter().find_map(|lang| text(&name(lang)))
}

fn document(html: &str) -> String {
    format!("data:text/html;base64,{}", base64(html.as_bytes()))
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

pub(super) fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}
