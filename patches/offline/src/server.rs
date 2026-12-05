use std::{
    sync::OnceLock,
    time::{SystemTime, UNIX_EPOCH},
};

use proxy::log;

use super::{
    boost::{self, Boost},
    calendar,
    club::{self, Membership},
    gifts, overrides,
    schedule::{self, Boosts},
};

const ASSETS: &str = "nyanko-assets.ponosgames.com";
const BACKUPS: &str = "nyanko-backups.ponosgames.com";
const EVENTS: &str = "nyanko-events.ponosgames.com";
const CLUB: &str = "nyanko-club.ponosgames.com";
const AUTH: &str = "nyanko-auth.ponosgames.com";
const MANAGED_ITEMS: &str = "nyanko-managed-item.ponosgames.com";
const ITEMS: &str = "nyanko-items.ponosgames.com";
const SAVE: &str = "nyanko-save.ponosgames.com";
pub(crate) const JSON: &str = "application/json";
const TSV: &str = "text/tab-separated-values";
const CODE_LETTERS: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
const INQUIRY_CODE: &str = "offline";
const UPLOAD: &str = "habaki/upload";
const NO_UPLOAD: &str = r#"{"url":"https://nyanko-save.ponosgames.com/habaki/upload","key":"","policy":"","x-amz-signature":"","x-amz-credential":"","x-amz-algorithm":"","x-amz-date":"","x-amz-security-token":""}"#;
const NO_NOTICES: &str = r#"{"notice":{"update":"2020-01-01 00:00:00","data":[]}}"#;
const PRESENTS: &str = "v3/presents/";
const RECEPTION: &str = "/reception";
const SPREAD: u64 = 365 * 86_400;

static FINGERPRINT: OnceLock<u64> = OnceLock::new();

pub(crate) struct Request {
    pub(crate) method: String,
    pub(crate) url: String,
    pub(crate) range: Option<String>,
    pub(crate) body: Vec<u8>,
}

pub(crate) enum Answer {
    Fail,
    Reply { code: i32, kind: &'static str, headers: Vec<(&'static str, String)>, body: Vec<u8> },
    Download { name: String, start: u64 },
    Claim { gift: u64, body: Vec<u8> },
}

pub(crate) fn answer(request: &Request) -> Answer {
    let Some((host, path)) = split(&request.url) else {
        return Answer::Fail;
    };
    let (path, query) = path.split_once('?').unwrap_or((path, ""));

    match host {
        ASSETS => download(path, request.range.as_deref()),
        BACKUPS => backups(query),
        EVENTS => events(path),
        CLUB => club(path),
        SAVE => save(request, path, query),
        AUTH | MANAGED_ITEMS | ITEMS => nonce(request, query).map_or(Answer::Fail, |nonce| service(host, path, &nonce)),
        _ => Answer::Fail,
    }
}

fn service(host: &str, path: &str, nonce: &str) -> Answer {
    match (host, path) {
        (AUTH, "v1/users" | "v1/user/password") => signed(nonce, &format!(r#"{{"password":"{}","passwordRefreshToken":"{}","accountCode":""}}"#, code(16), code(32))),
        (AUTH, "v1/tokens") => signed(nonce, &format!(r#"{{"token":"{}"}}"#, code(40))),
        (MANAGED_ITEMS, "v1/managed-items") => signed(nonce, "{}"),
        (ITEMS, "v4/presents") => signed(nonce, &gifts::list()),
        (ITEMS, "v4/presents/count") => signed(nonce, &format!(r#"{{"count":{}}}"#, gifts::count())),
        (ITEMS, _) => path.strip_prefix(PRESENTS).and_then(|rest| rest.strip_suffix(RECEPTION)).and_then(gifts::claim).map_or(Answer::Fail, |gift| Answer::Claim { gift, body: envelope(nonce, "{}").into_bytes() }),
        _ => Answer::Fail,
    }
}

fn save(request: &Request, path: &str, query: &str) -> Answer {
    match path {
        "v2/save/key" => nonce(request, query).map_or(Answer::Fail, |nonce| signed(&nonce, NO_UPLOAD)),
        UPLOAD => Answer::Reply { code: 204, kind: JSON, headers: Vec::new(), body: Vec::new() },
        _ => Answer::Fail,
    }
}

fn signed(nonce: &str, payload: &str) -> Answer {
    json(200, &envelope(nonce, payload))
}

fn envelope(nonce: &str, payload: &str) -> String {
    format!(r#"{{"statusCode":1,"nonce":"{nonce}","payload":{payload}}}"#)
}

fn nonce(request: &Request, query: &str) -> Option<String> {
    parameter(query, "nonce").map(str::to_string).or_else(|| {
        let body = std::str::from_utf8(&request.body).ok()?;
        let rest = body.split_once(r#""nonce""#)?.1.trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
        rest.split_once('"').map(|(nonce, _)| nonce.to_string())
    })
}

fn split(url: &str) -> Option<(&str, &str)> {
    let rest = url.strip_prefix("https://")?;
    Some(rest.split_once('/').unwrap_or((rest, "")))
}

fn download(path: &str, range: Option<&str>) -> Answer {
    let name = path.split_once("/download/").map(|(_, name)| name).filter(|name| is_payload(name));

    name.map_or(Answer::Fail, |name| Answer::Download { name: name.to_string(), start: range.and_then(range_start).unwrap_or(0) })
}

fn is_payload(name: &str) -> bool {
    name.strip_suffix(".zip").is_some_and(|stem| !stem.is_empty() && stem.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
}

fn range_start(range: &str) -> Option<u64> {
    range.trim().strip_prefix("bytes=")?.split_once('-')?.0.trim().parse().ok()
}

fn backups(query: &str) -> Answer {
    match parameter(query, "action") {
        Some("createAccount") => json(200, &format!(r#"{{"success":true,"accountId":"{INQUIRY_CODE}"}}"#)),
        Some("getTime") => json(200, &format!(r#"{{"success":true,"timestamp":{}}}"#, now())),
        Some("canBackup") => json(200, r#"{"success":true}"#),
        _ => Answer::Fail,
    }
}

fn events(path: &str) -> Answer {
    let file = path.rsplit('/').next().unwrap_or("");

    match file {
        "sale.tsv" | "gatya.tsv" => {
            let files = schedule::generate(calendar::now(), &overrides::load());
            let body = if file == "sale.tsv" { files.sale } else { files.gatya };
            Answer::Reply { code: 200, kind: TSV, headers: Vec::new(), body: body.into_bytes() }
        }
        "item.tsv" => {
            let boosts = Boosts { ticket: boost::on(Boost::Ticket), club: boost::on(Boost::Club) };
            Answer::Reply { code: 200, kind: TSV, headers: Vec::new(), body: schedule::items(calendar::now(), &overrides::load(), boosts).into_bytes() }
        }
        "control.json" => json(200, &format!(r#"{{"timestamp":{}}}"#, generation())),
        "event.json" => json(200, NO_NOTICES),
        _ if file.starts_with("adcontrol") => json(200, r#"{"ad_control":[]}"#),
        _ => Answer::Fail,
    }
}

fn club(path: &str) -> Answer {
    match (path.rsplit('/').next(), club::member()) {
        (Some(page @ ("info.php" | "check.php")), Some(member)) => json(200, &membership(page == "check.php", &member)),
        (Some("info.php" | "check.php"), None) => Answer::Reply { code: 404, kind: JSON, headers: Vec::new(), body: Vec::new() },
        _ => Answer::Fail,
    }
}

fn membership(check: bool, member: &Membership) -> String {
    let period = |(start, end): (u64, u64)| format!(r#"{{"startTimestamp":{start},"endTimestamp":{end}}}"#);
    let next = member.next.map_or_else(String::new, |next| format!(r#","next":{}"#, period(next)));
    let extension = if check { format!(r#","isExtension":{}"#, member.renewable) } else { String::new() };
    format!(r#"{{"clubId":0,"accumulationCount":{},"validPeriod":{{"total":{},"now":{}{next}}}{extension}}}"#, member.count, period(member.total), period(member.now))
}

fn json(code: i32, body: &str) -> Answer {
    Answer::Reply { code, kind: JSON, headers: Vec::new(), body: body.as_bytes().to_vec() }
}

fn parameter<'a>(query: &'a str, key: &str) -> Option<&'a str> {
    query.split('&').find_map(|pair| pair.split_once('=').filter(|(name, _)| *name == key).map(|(_, value)| value))
}

pub(crate) fn generation() -> i64 {
    let offset = *FINGERPRINT.get_or_init(fingerprint) % SPREAD;

    calendar::last_switch() - 1 - offset as i64
}

fn fingerprint() -> u64 {
    let identity = proxy::own_build_id().unwrap_or_else(|| {
        log::warn("offline: the patch library's build ID could not be read; a new build refreshes the events only at the next switch");
        Vec::new()
    });
    let fingerprint = overrides::fingerprint(&identity);

    log::info(&format!("offline: event data fingerprint {fingerprint:016x}"));
    fingerprint
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_secs())
}

fn code(len: usize) -> String {
    let mut seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |elapsed| elapsed.as_nanos() as u64) | 1;

    (0..len)
        .map(|_| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            char::from(CODE_LETTERS[(seed >> 33) as usize % CODE_LETTERS.len()])
        })
        .collect()
}
