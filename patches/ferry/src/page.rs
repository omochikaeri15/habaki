const STYLE: &str = include_str!("../embed/web/page.css");
const SCRIPT: &str = "function status(t){document.getElementById('status').textContent=t}";
const BACK: &str = "ferry://close";
const MAIN: &str = "ferry://main";
const RESTORE: &str = "<hr><div class=\"text\">Swaps this save with the one an import replaced</div><div class=\"actions\"><a class=\"button\" href=\"ferry://restore\">Restore backup</a></div>";

pub(crate) struct Pictures {
    pub(crate) header: Option<Vec<u8>>,
    pub(crate) footer: Option<Vec<u8>>,
}

pub(crate) fn document(pictures: &Pictures, fallback: Option<(&str, &str)>, restorable: bool) -> String {
    let note = fallback.map_or_else(String::new, |(exports, imports)| format!("<br>Exports go to {}<br>Imports come from {}", escape(exports), escape(imports)));
    let restore = if restorable { RESTORE } else { "" };
    shell(
        pictures,
        &format!(
            "<div class=\"text\">Importing replaces this save and restarts the game{note}</div><div class=\"actions\"><a class=\"button\" href=\"ferry://export\">Export to…</a><a class=\"button\" href=\"ferry://import\">Import from…</a></div><p id=\"status\" class=\"status\"></p>{restore}<hr><div class=\"actions\"><a class=\"button back\" href=\"{BACK}\">Back to the title screen</a></div>"
        ),
    )
}

pub(crate) fn warning(pictures: &Pictures, text: &str, note: &str) -> String {
    shell(
        pictures,
        &format!(
            "<p class=\"status\">{}</p><p class=\"note\">{}</p><div class=\"actions\"><a class=\"button anyway\" href=\"ferry://anyway\">Import anyway</a></div><p id=\"status\" class=\"status\"></p><hr><div class=\"actions\"><a class=\"button back\" href=\"{MAIN}\">Back to the save screen</a></div>",
            escape(text),
            escape(note),
        ),
    )
}

fn shell(pictures: &Pictures, body: &str) -> String {
    let frame = |picture: &Option<Vec<u8>>, band: &str| picture.as_ref().map_or_else(|| format!("<div class=\"{band}\"></div>"), |bytes| format!("<img class=\"frame\" src=\"data:image/png;base64,{}\">", base64(bytes)));
    let html = format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1.0,minimum-scale=1.0,maximum-scale=1.0,user-scalable=0,viewport-fit=cover\"><title>Save data</title><style>{STYLE}</style><script>{SCRIPT}</script></head><body><div class=\"page\">{}<h1>Save data</h1><hr>{body}{}</div></body></html>",
        frame(&pictures.header, "band"),
        frame(&pictures.footer, "band bottom"),
    );
    format!("data:text/html;charset=utf-8;base64,{}", base64(html.as_bytes()))
}

pub(crate) fn status(text: &str) -> String {
    format!("status({})", quoted(text))
}

fn quoted(text: &str) -> String {
    let mut script = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => script.push_str("\\\""),
            '\\' => script.push_str("\\\\"),
            '<' => script.push_str("\\u003c"),
            c if c.is_control() => {}
            c => script.push(c),
        }
    }
    script.push('"');
    script
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let word = chunk.iter().enumerate().fold(0u32, |word, (i, &byte)| word | u32::from(byte) << (16 - 8 * i));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(TABLE[((word >> (18 - 6 * i)) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}
