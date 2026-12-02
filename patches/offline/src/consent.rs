use std::{
    collections::VecDeque,
    ffi::{CStr, c_void},
    mem,
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

use proxy::log;

use super::{
    club,
    jni::{Env, Method, Object, Shared},
    varargs::Args,
};

const PAGES: &[(&str, &str)] = &[
    ("/license_agree.html", "ponos-api://function?agree=1"),
    ("/gdpr.html", "ponos-api://function?gdpr=1&s0=1&s1=1&s2=1"),
    ("/age/", "ponos-api://function?ad=1"),
];
const CLUB: &str = "/club/";
const CLOSE: &str = "function://close";
const FRAME: i32 = 4;

type OnFilter = unsafe extern "C" fn(*mut c_void, Object, i32, Object) -> u8;

struct Consent {
    set_url: Shared,
    set_url_with_cookies: Shared,
    on_filter: OnFilter,
}

static CONSENT: OnceLock<Consent> = OnceLock::new();
static ANSWERS: Mutex<VecDeque<(i32, &'static str)>> = Mutex::new(VecDeque::new());
static CLUB_FLIP: AtomicBool = AtomicBool::new(false);

pub(crate) fn resolve(env: Env, activity: Object) {
    let Some(consent) = find(env, activity) else {
        log::warn("offline: the consent WebView calls could not be resolved; the consent pages will try to load");
        return;
    };

    if CONSENT.set(consent).is_err() {
        log::warn("offline: the consent WebView calls were resolved twice");
    }
}

fn find(env: Env, activity: Object) -> Option<Consent> {
    Some(Consent {
        set_url: Shared(env.method(activity, c"setWebViewUrl", c"(ILjava/lang/String;)V")?),
        set_url_with_cookies: Shared(env.method(activity, c"setWebViewUrl", c"(ILjava/lang/String;[Ljava/lang/String;)V")?),
        on_filter: unsafe { mem::transmute::<*mut c_void, OnFilter>(game(c"Java_jp_co_ponos_battlecats_MyActivity_onWebViewFilter")?) },
    })
}

fn game(name: &CStr) -> Option<*mut c_void> {
    proxy::original(name).map(|symbol| symbol.as_ptr())
}

pub(crate) fn intercept(env: Env, method: Method, mut args: Args) -> bool {
    if CONSENT.get().is_none_or(|consent| method.is_null() || (consent.set_url.0 != method && consent.set_url_with_cookies.0 != method)) {
        return false;
    }

    let (handle, url) = unsafe { (args.int(), args.object()) };
    let Some(url) = env.read_string(url) else {
        return false;
    };
    let answer = if url.contains(CLUB) {
        CLUB_FLIP.store(true, Ordering::Release);
        log::info(&format!("offline: club page in WebView {handle} flips the club and is closed without loading"));
        CLOSE
    } else {
        let Some(&(page, answer)) = PAGES.iter().find(|(page, _)| url.contains(page)) else {
            return false;
        };
        log::info(&format!("offline: consent page {page} in WebView {handle} will be answered without loading it"));
        answer
    };

    match ANSWERS.lock() {
        Ok(mut queue) => queue.push_back((handle, answer)),
        Err(_) => log::error("offline: the consent queue is poisoned"),
    }

    true
}

pub(crate) fn drain(env: Env, class: Object) {
    let Some(consent) = CONSENT.get() else {
        return;
    };

    if CLUB_FLIP.swap(false, Ordering::AcqRel) {
        club::flip();
    }

    let answers: Vec<(i32, &str)> = ANSWERS.lock().map(|mut queue| queue.drain(..).collect()).unwrap_or_default();

    for (handle, answer) in answers {
        if !env.push_frame(FRAME) {
            log::error("offline: no room for local references answering a consent page");
            return;
        }

        let url = env.string(answer);

        if url.is_null() {
            log::error("offline: a consent answer URL could not be made");
        } else {
            let consumed = unsafe { (consent.on_filter)(env.raw(), class, handle, url) };
            log::info(&format!("offline: answer {answer} delivered for WebView {handle}, consumed {consumed}"));
        }

        env.pop_frame();
    }
}
