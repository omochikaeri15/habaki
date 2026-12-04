const STYLE: &str = "html,body{height:100%}body{margin:0;padding:0;background:#eada8f;font-family:sans-serif;font-size:small;text-align:center;-webkit-text-size-adjust:none}.page{max-width:780px;min-height:100%;margin:0 auto;background:#ffee9c}.frame{display:block;width:100%}.band{height:14px;background:linear-gradient(#ffe066,#c8901a);border-bottom:3px solid #5a3a06}.band.bottom{border-bottom:0;border-top:3px solid #5a3a06}h1{margin:14px 0 10px;font-size:x-large;color:#630;text-shadow:0 -1px 1px rgba(0,0,0,.2),0 1px 1px rgba(0,0,0,.1)}hr{width:97%;height:0;margin:8px auto;border:0;border-top:2px solid #e2af27}.actions{width:96%;margin:0 auto;padding:5px 0}.button{display:block;box-sizing:border-box;width:90%;max-width:500px;margin:0 auto 1em;padding:8px;border:2px solid #000;border-radius:16px;font-size:large;font-weight:bold;color:#fff;text-decoration:none;text-shadow:0 -1px 1px rgba(0,0,0,.2),0 1px 1px #000;box-shadow:0 1px 2px rgba(0,0,0,.4);background:linear-gradient(0deg,#eb8900,#ffd10a)}.button.back{background:#888}.button.anyway{display:none;background:#e00}.status{width:96%;min-height:1.2em;margin:4px auto;font-size:medium;font-weight:bold;color:#630}.note{width:96%;margin:0 auto 6px;font-weight:bold;color:#c00}.text{width:96%;margin:0 auto 10px;padding:5px 0;text-align:center}";
const SCRIPT: &str = "function show(t,n,w){document.getElementById('status').textContent=t;document.getElementById('note').textContent=n;document.getElementById('anyway').style.display=w?'block':'none'}function status(t){show(t,'',false)}function warn(t,n){show(t,n,true)}";
const BACK: &str = "ferry://close";

pub(crate) struct Pictures {
    pub(crate) header: Option<Vec<u8>>,
    pub(crate) footer: Option<Vec<u8>>,
}

pub(crate) fn document(pictures: &Pictures, fallback: Option<&str>) -> String {
    let frame = |picture: &Option<Vec<u8>>, band: &str| picture.as_ref().map_or_else(|| format!("<div class=\"{band}\"></div>"), |bytes| format!("<img class=\"frame\" src=\"data:image/png;base64,{}\">", base64(bytes)));
    let note = fallback.map_or_else(String::new, |location| format!("<br>Exports go to Download<br>Imports come from {}", escape(location)));
    let html = format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1.0,minimum-scale=1.0,maximum-scale=1.0,user-scalable=0,viewport-fit=cover\"><title>Save data</title><style>{STYLE}</style><script>{SCRIPT}</script></head><body><div class=\"page\">{}<h1>Save data</h1><hr><div class=\"actions\"><a class=\"button\" href=\"ferry://export\">Export to…</a><a class=\"button\" href=\"ferry://import\">Import from…</a></div><p id=\"status\" class=\"status\"></p><p id=\"note\" class=\"note\"></p><div class=\"actions\"><a id=\"anyway\" class=\"button anyway\" href=\"ferry://anyway\">Import anyway</a></div><hr><div class=\"text\">Importing replaces this save and restarts the game{note}</div><div class=\"actions\"><a class=\"button back\" href=\"{BACK}\">Back to the title screen</a></div>{}</div></body></html>",
        frame(&pictures.header, "band"),
        frame(&pictures.footer, "band bottom"),
    );
    format!("data:text/html;charset=utf-8;base64,{}", base64(html.as_bytes()))
}

pub(crate) fn status(text: &str) -> String {
    format!("status({})", quoted(text))
}

pub(crate) fn warn(text: &str, note: &str) -> String {
    format!("warn({},{})", quoted(text), quoted(note))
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
