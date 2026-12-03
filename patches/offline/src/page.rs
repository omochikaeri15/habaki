use std::sync::Mutex;

use proxy::log;

use super::packs;

static PICTURES: Mutex<Vec<(String, Option<String>)>> = Mutex::new(Vec::new());

pub(super) fn picture(file: &str) -> Option<String> {
    if let Ok(pictures) = PICTURES.lock()
        && let Some((_, data)) = pictures.iter().find(|(known, _)| known == file)
    {
        return data.clone();
    }

    let data = packs::read(file).map(|bytes| format!("data:image/png;base64,{}", base64(&bytes)));
    if data.is_none() {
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

pub(super) fn document(html: &str) -> String {
    format!("data:text/html;base64,{}", base64(html.as_bytes()))
}

pub(super) fn base64(bytes: &[u8]) -> String {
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
