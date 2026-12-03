use std::{
    collections::{HashMap, HashSet, VecDeque},
    ffi::{CStr, c_void},
    mem,
    sync::{
        LazyLock, Mutex, OnceLock,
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
const INQUIRY: &str = "\noffline\n";
const FIRST_VIEW: i32 = 0x4000_0000;
const FIRST_ALERT: i32 = 0x5000_0000;
const OK: i32 = 0;
const IMAGE_SIZE: i32 = 64;
const FRAME: i32 = 4;

type OnFilter = unsafe extern "C" fn(*mut c_void, Object, i32, Object) -> u8;
type OnButton = unsafe extern "C" fn(*mut c_void, Object, i32);
type OnAlert = unsafe extern "C" fn(*mut c_void, Object, i32, i32);

struct Java {
    new_view: Shared,
    new_button: Shared,
    set_url: Shared,
    set_url_with_cookies: Shared,
    get_url: Shared,
    new_alert: Shared,
    show_alert: Shared,
    can_go_back: Shared,
    with_view: Vec<Shared>,
    with_alert: Vec<Shared>,
    truths: Vec<Shared>,
    sizes: Vec<Shared>,
    on_filter: OnFilter,
    on_button: OnButton,
    on_alert: OnAlert,
}

struct View {
    url: Option<String>,
    buttons: Vec<i32>,
    answered: bool,
    stubborn: bool,
}

enum Action {
    Answer { handle: i32, answer: &'static str },
    Dismiss { alert: i32 },
}

struct State {
    next_view: i32,
    next_alert: i32,
    views: HashMap<i32, View>,
    buttons: HashMap<i32, Option<i32>>,
    alerts: HashSet<i32>,
    queue: VecDeque<Action>,
}

static JAVA: OnceLock<Java> = OnceLock::new();
static STATE: LazyLock<Mutex<State>> = LazyLock::new(|| Mutex::new(State { next_view: FIRST_VIEW, next_alert: FIRST_ALERT, views: HashMap::new(), buttons: HashMap::new(), alerts: HashSet::new(), queue: VecDeque::new() }));
static CLUB_FLIP: AtomicBool = AtomicBool::new(false);

pub(crate) fn resolve(env: Env, activity: Object) {
    let Some(java) = find(env, activity) else {
        log::warn("offline: the WebView calls could not be resolved; web pages and alerts will show");
        return;
    };

    if JAVA.set(java).is_err() {
        log::warn("offline: the WebView calls were resolved twice");
    }
}

fn find(env: Env, activity: Object) -> Option<Java> {
    let method = |name: &CStr, signature: &CStr| env.method(activity, name, signature).map(Shared);
    let all = |list: &[(&CStr, &CStr)]| list.iter().map(|(name, signature)| method(name, signature)).collect::<Option<Vec<Shared>>>();

    Some(Java {
        new_view: method(c"newWebView", c"(IIIIIIII)I")?,
        new_button: method(c"newButton", c"(IZ)I")?,
        set_url: method(c"setWebViewUrl", c"(ILjava/lang/String;)V")?,
        set_url_with_cookies: method(c"setWebViewUrl", c"(ILjava/lang/String;[Ljava/lang/String;)V")?,
        get_url: method(c"getWebViewUrl", c"(I)Ljava/lang/String;")?,
        new_alert: method(c"newAlert", c"(Ljava/lang/String;[Ljava/lang/String;)I")?,
        show_alert: method(c"showAlert", c"(I)V")?,
        can_go_back: method(c"webViewCanGoBack", c"(I)Z")?,
        with_view: all(&[
            (c"deleteView", c"(I)V"),
            (c"setViewFrame", c"(IIIII)V"),
            (c"setViewVisible", c"(IZ)V"),
            (c"setViewEnabled", c"(IZ)V"),
            (c"setViewAlpha", c"(II)V"),
            (c"webViewGoBack", c"(I)V"),
            (c"webViewReload", c"(I)V"),
            (c"webViewResize", c"(IIIII)V"),
            (c"evalWebView", c"(ILjava/lang/String;)V"),
            (c"evalWebView", c"(ILjava/lang/String;I)V"),
            (c"setButtonImage", c"(ILjava/lang/String;)V"),
            (c"setButtonText", c"(ILjava/lang/String;)V"),
        ])?,
        with_alert: all(&[(c"addActionAlert", c"(ILjava/lang/String;)V"), (c"hideAlert", c"(I)V"), (c"deleteAlert", c"(I)V")])?,
        truths: all(&[(c"isViewVisible", c"(I)Z"), (c"isViewEnabled", c"(I)Z")])?,
        sizes: all(&[(c"getButtonImageWidth", c"(ILjava/lang/String;)I"), (c"getButtonImageHeight", c"(ILjava/lang/String;)I")])?,
        on_filter: unsafe { mem::transmute::<*mut c_void, OnFilter>(game(c"Java_jp_co_ponos_battlecats_MyActivity_onWebViewFilter")?) },
        on_button: unsafe { mem::transmute::<*mut c_void, OnButton>(game(c"Java_jp_co_ponos_battlecats_MyActivity_onButtonClick")?) },
        on_alert: unsafe { mem::transmute::<*mut c_void, OnAlert>(game(c"Java_jp_co_ponos_battlecats_MyActivity_onAlertClick")?) },
    })
}

fn game(name: &CStr) -> Option<*mut c_void> {
    proxy::original(name).map(|symbol| symbol.as_ptr())
}

fn java(method: Method) -> Option<&'static Java> {
    JAVA.get().filter(|_| !method.is_null())
}

fn is(list: &[Shared], method: Method) -> bool {
    list.iter().any(|id| id.0 == method)
}

fn with_state<T>(what: &str, run: impl FnOnce(&mut State) -> T) -> Option<T> {
    match STATE.lock() {
        Ok(mut state) => Some(run(&mut state)),
        Err(_) => {
            log::error(&format!("offline: the view state is poisoned while {what}"));
            None
        }
    }
}

impl State {
    fn owns(&self, handle: i32) -> bool {
        self.views.contains_key(&handle) || self.buttons.contains_key(&handle)
    }
}

pub(crate) fn idle() -> bool {
    with_state("checking for open views", |state| state.queue.is_empty() && state.views.values().all(|view| view.answered)).unwrap_or(false)
}

pub(crate) fn int_call(env: Env, method: Method, mut args: Args) -> Option<i32> {
    let java = java(method)?;

    if java.new_view.0 == method {
        return with_state("making a view", |state| {
            let handle = state.next_view;
            state.next_view += 1;
            state.views.insert(handle, View { url: None, buttons: Vec::new(), answered: false, stubborn: false });
            log::info(&format!("offline: WebView {handle} is kept off the screen"));
            handle
        });
    }

    if java.new_button.0 == method {
        let parent = unsafe { args.int() };
        return with_state("making a button", |state| {
            let handle = state.next_view;
            state.next_view += 1;
            match state.views.get_mut(&parent) {
                Some(view) => {
                    view.buttons.push(handle);
                    state.buttons.insert(handle, Some(parent));
                }
                None => {
                    log::info(&format!("offline: button {handle} stands alone (parent {parent}); it is pressed at the next frame"));
                    state.buttons.insert(handle, None);
                }
            }
            handle
        });
    }

    if is(&java.sizes, method) {
        let handle = unsafe { args.int() };
        return with_state("measuring a button", |state| state.owns(handle).then_some(IMAGE_SIZE))?;
    }

    if java.new_alert.0 == method {
        let text = env.read_string(unsafe { args.object() })?;
        if !text.contains(INQUIRY) {
            return None;
        }
        return with_state("making an alert", |state| {
            let handle = state.next_alert;
            state.next_alert += 1;
            state.alerts.insert(handle);
            log::info(&format!("offline: the inquiry code alert {handle} is kept off the screen"));
            handle
        });
    }

    None
}

pub(crate) fn bool_call(method: Method, mut args: Args) -> Option<u8> {
    let java = java(method)?;
    let truth = if is(&java.truths, method) {
        1
    } else if java.can_go_back.0 == method {
        0
    } else {
        return None;
    };

    let handle = unsafe { args.int() };
    with_state("asking about a view", |state| state.owns(handle).then_some(truth))?
}

pub(crate) fn object_call(env: Env, method: Method, mut args: Args) -> Option<Object> {
    let java = java(method)?;
    if java.get_url.0 != method {
        return None;
    }

    let handle = unsafe { args.int() };
    let url = with_state("reading a view's URL", |state| state.views.get(&handle).map(|view| view.url.clone().unwrap_or_default()))??;
    Some(env.string(&url))
}

pub(crate) fn void_call(env: Env, method: Method, mut args: Args) -> bool {
    let Some(java) = java(method) else {
        return false;
    };

    if java.set_url.0 == method || java.set_url_with_cookies.0 == method {
        let (handle, url) = unsafe { (args.int(), args.object()) };
        let Some(url) = env.read_string(url) else {
            return false;
        };
        return with_state("loading a page", |state| open(state, handle, url)).unwrap_or(false);
    }

    if is(&java.with_view, method) {
        let handle = unsafe { args.int() };
        return with_state("touching a view", |state| {
            if !state.owns(handle) {
                if java.with_view[0].0 == method {
                    log::info(&format!("offline: view {handle} is deleted by the game itself"));
                }
                return false;
            }
            if java.with_view[0].0 == method {
                state.buttons.remove(&handle);
                if let Some(view) = state.views.remove(&handle) {
                    for button in view.buttons {
                        state.buttons.remove(&button);
                    }
                }
            }
            true
        })
        .unwrap_or(false);
    }

    if java.show_alert.0 == method || is(&java.with_alert, method) {
        let handle = unsafe { args.int() };
        return with_state("touching an alert", |state| {
            if !state.alerts.contains(&handle) {
                return false;
            }
            if java.show_alert.0 == method {
                state.queue.push_back(Action::Dismiss { alert: handle });
            } else if java.with_alert[2].0 == method {
                state.alerts.remove(&handle);
            }
            true
        })
        .unwrap_or(false);
    }

    false
}

fn open(state: &mut State, handle: i32, url: String) -> bool {
    let Some(view) = state.views.get_mut(&handle) else {
        return false;
    };

    let answer = if url.contains(CLUB) {
        CLUB_FLIP.store(true, Ordering::Release);
        log::info(&format!("offline: club page in WebView {handle} flips the club and is closed without loading"));
        CLOSE
    } else if let Some(&(page, answer)) = PAGES.iter().find(|(page, _)| url.contains(page)) {
        log::info(&format!("offline: consent page {page} in WebView {handle} is answered without loading"));
        answer
    } else {
        log::info(&format!("offline: web page {url} in WebView {handle} is closed without loading"));
        CLOSE
    };

    view.url = Some(url);
    state.queue.push_back(Action::Answer { handle, answer });
    true
}

pub(crate) fn drain(env: Env, class: Object) {
    let Some(java) = JAVA.get() else {
        return;
    };

    if CLUB_FLIP.swap(false, Ordering::AcqRel) {
        club::flip();
    }

    let actions: Vec<Action> = with_state("draining", |state| state.queue.drain(..).collect()).unwrap_or_default();

    for action in actions {
        if !env.push_frame(FRAME) {
            log::error("offline: no room for local references answering a view");
            return;
        }

        match action {
            Action::Answer { handle, answer } => {
                let url = env.string(answer);
                let consumed = if url.is_null() { 0 } else { unsafe { (java.on_filter)(env.raw(), class, handle, url) } };
                log::info(&format!("offline: answer {answer} delivered for WebView {handle}, consumed {consumed}"));
                with_state("marking a view answered", |state| {
                    if let Some(view) = state.views.get_mut(&handle) {
                        view.answered = true;
                    }
                });
                if consumed == 0 {
                    with_state("remembering a stubborn view", |state| {
                        if let Some(view) = state.views.get_mut(&handle) {
                            view.stubborn = true;
                        }
                    });
                }
            }
            Action::Dismiss { alert } => {
                log::info(&format!("offline: alert {alert} is dismissed"));
                unsafe { (java.on_alert)(env.raw(), class, alert, OK) };
            }
        }

        env.pop_frame();
    }

    let presses: Vec<i32> = with_state("collecting buttons to press", |state| {
        let mut presses: Vec<i32> = state.buttons.iter().filter(|(_, parent)| parent.is_none()).map(|(handle, _)| *handle).collect();
        presses.extend(state.views.values().filter(|view| view.stubborn).flat_map(|view| view.buttons.iter().copied()));
        presses.sort_unstable();
        presses
    })
    .unwrap_or_default();

    for button in presses {
        if !env.push_frame(FRAME) {
            log::error("offline: no room for local references pressing a button");
            return;
        }
        log::info(&format!("offline: pressing button {button}"));
        unsafe { (java.on_button)(env.raw(), class, button) };
        env.pop_frame();
    }
}
