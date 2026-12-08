use std::{
    collections::{HashMap, HashSet, VecDeque},
    ffi::{CStr, c_void},
    mem,
    sync::{
        LazyLock, Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

use proxy::{dispatch, jni::{Env, Method, Object, Shared, Value}, log, varargs::Args};

use crate::domains::club;

use super::{agenda, gacha, news, page::Rendered, stage};

const PAGES: &[(&str, &str)] = &[
    ("/license_agree.html", "ponos-api://function?agree=1"),
    ("/gdpr.html", "ponos-api://function?gdpr=1&s0=1&s1=1&s2=1"),
    ("/age/", "ponos-api://function?ad=1"),
];
const SHOWN: &[&str] = &["file:///android_asset/user_info_", "file:///android_asset/charaname_", "file:///android_asset/slotname_", "data:"];
const CLUB: &str = "/club/";
const GOLD_PASS: &str = "/goldmembers";
const CLOSE: &str = "function://close";
const INQUIRY: &str = "\noffline\n";
const FIRST_VIEW: i32 = 0x4000_0000;
const FIRST_ALERT: i32 = 0x5000_0000;
const OK: i32 = 0;
const IMAGE_SIZE: i32 = 64;
const FRAME: i32 = 4;
const MADE: usize = 8;

type OnFilter = unsafe extern "C" fn(*mut c_void, Object, i32, Object) -> u8;
type OnButton = unsafe extern "C" fn(*mut c_void, Object, i32);
type OnAlert = unsafe extern "C" fn(*mut c_void, Object, i32, i32);

#[derive(Clone, Copy)]
enum Shape {
    Handle,
    HandleInts(usize),
    HandleBool,
    HandleInt,
    HandleString,
    HandleStringInt,
}

const WITH_VIEW: [(&CStr, &CStr, Shape); 12] = [
    (c"deleteView", c"(I)V", Shape::Handle),
    (c"setViewFrame", c"(IIIII)V", Shape::HandleInts(4)),
    (c"setViewVisible", c"(IZ)V", Shape::HandleBool),
    (c"setViewEnabled", c"(IZ)V", Shape::HandleBool),
    (c"setViewAlpha", c"(II)V", Shape::HandleInt),
    (c"webViewGoBack", c"(I)V", Shape::Handle),
    (c"webViewReload", c"(I)V", Shape::Handle),
    (c"webViewResize", c"(IIIII)V", Shape::HandleInts(4)),
    (c"evalWebView", c"(ILjava/lang/String;)V", Shape::HandleString),
    (c"evalWebView", c"(ILjava/lang/String;I)V", Shape::HandleStringInt),
    (c"setButtonImage", c"(ILjava/lang/String;)V", Shape::HandleString),
    (c"setButtonText", c"(ILjava/lang/String;)V", Shape::HandleString),
];

struct Java {
    new_view: Shared,
    new_button: Shared,
    set_url: Shared,
    set_url_with_cookies: Shared,
    get_url: Shared,
    new_alert: Shared,
    show_alert: Shared,
    can_go_back: Shared,
    eval: Shared,
    with_view: Vec<Shared>,
    with_alert: Vec<Shared>,
    truths: Vec<Shared>,
    sizes: Vec<Shared>,
    on_filter: OnFilter,
    on_button: OnButton,
    on_alert: OnAlert,
}

struct Replay {
    at: usize,
    ints: Vec<i32>,
    text: Option<String>,
    tail: Option<i32>,
}

struct Pictures {
    batches: Vec<String>,
    next: usize,
    ready: bool,
}

impl Pictures {
    fn waiting(&self) -> bool {
        self.ready && self.next < self.batches.len()
    }
}

struct View {
    url: Option<String>,
    buttons: Vec<i32>,
    answered: bool,
    stubborn: bool,
    made: [i32; MADE],
    real: Option<i32>,
    pending: Vec<Replay>,
    pictures: Option<Pictures>,
}

struct Button {
    parent: Option<i32>,
    real: Option<i32>,
    made: [i32; 2],
    pending: Vec<Replay>,
}

enum Action {
    Answer { handle: i32, answer: &'static str },
    Dismiss { alert: i32 },
}

struct State {
    next_view: i32,
    next_alert: i32,
    views: HashMap<i32, View>,
    buttons: HashMap<i32, Button>,
    alerts: HashSet<i32>,
    queue: VecDeque<Action>,
    fakes: HashMap<i32, i32>,
    latest: Option<i32>,
    activity: Option<Shared>,
}

static JAVA: OnceLock<Java> = OnceLock::new();
static STATE: LazyLock<Mutex<State>> = LazyLock::new(|| Mutex::new(State { next_view: FIRST_VIEW, next_alert: FIRST_ALERT, views: HashMap::new(), buttons: HashMap::new(), alerts: HashSet::new(), queue: VecDeque::new(), fakes: HashMap::new(), latest: None, activity: None }));
static CLUB_FLIP: AtomicBool = AtomicBool::new(false);

pub(crate) fn resolve(env: Env, activity: Object) {
    let Some(java) = find(env, activity) else {
        log::warn("offline: the WebView calls could not be resolved; web pages and alerts will show");
        return;
    };

    if JAVA.set(java).is_err() {
        log::warn("offline: the WebView calls were resolved twice");
        return;
    }

    if !dispatch::translate(fake_of) {
        log::warn("offline: shown pages cannot be told apart from the game's views; their links and buttons go astray");
    }

    if !dispatch::finished(loaded) {
        log::warn("offline: finished pages are not reported; local pages too large to show whole stay without their pictures");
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
        eval: method(c"evalWebView", c"(ILjava/lang/String;)V")?,
        with_view: WITH_VIEW.iter().map(|(name, signature, _)| method(name, signature)).collect::<Option<Vec<Shared>>>()?,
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

    fn real_of(&self, handle: i32) -> Option<i32> {
        self.views.get(&handle).and_then(|view| view.real).or_else(|| self.buttons.get(&handle).and_then(|button| button.real))
    }

    fn adopt(&mut self, fake: i32, real: i32) {
        self.fakes.insert(real, fake);
        if let Some(view) = self.views.get_mut(&fake) {
            view.real = Some(real);
        } else if let Some(button) = self.buttons.get_mut(&fake) {
            button.real = Some(real);
        }
    }

    fn forget(&mut self, handle: i32) {
        if let Some(real) = self.real_of(handle) {
            self.fakes.remove(&real);
        }
        self.buttons.remove(&handle);
        if let Some(view) = self.views.remove(&handle) {
            if let Some(pictures) = view.pictures.filter(|pictures| pictures.next < pictures.batches.len()) {
                log::info(&format!("offline: WebView {handle} is gone with {} of {} picture batches unsent", pictures.batches.len() - pictures.next, pictures.batches.len()));
            }
            for button in view.buttons {
                if let Some(real) = self.buttons.get(&button).and_then(|button| button.real) {
                    self.fakes.remove(&real);
                }
                self.buttons.remove(&button);
            }
        }
        if self.latest == Some(handle) {
            self.latest = None;
        }
    }
}

pub(crate) fn idle() -> bool {
    with_state("checking for open views", |state| state.queue.is_empty() && state.views.values().all(|view| view.answered)).unwrap_or(false)
}

fn shown(url: &str) -> bool {
    SHOWN.iter().any(|prefix| url.starts_with(prefix))
}

pub(crate) fn int_call(env: Env, activity: Object, method: Method, mut args: Args) -> Option<i32> {
    let java = java(method)?;

    if java.new_view.0 == method {
        let mut made = [0; MADE];
        for slot in &mut made {
            *slot = unsafe { args.int() };
        }
        return with_state("making a view", |state| {
            let handle = state.next_view;
            state.next_view += 1;
            state.views.insert(handle, View { url: None, buttons: Vec::new(), answered: false, stubborn: false, made, real: None, pending: Vec::new(), pictures: None });
            state.latest = Some(handle);
            log::info(&format!("offline: WebView {handle} is kept off the screen"));
            handle
        });
    }

    if java.new_button.0 == method {
        let (parent, flag) = unsafe { (args.int(), args.int()) };
        let (handle, real_parent) = with_state("making a button", |state| {
            let handle = state.next_view;
            state.next_view += 1;
            let real_parent = match state.views.get_mut(&parent) {
                Some(view) => {
                    view.buttons.push(handle);
                    state.buttons.insert(handle, Button { parent: Some(parent), real: None, made: [parent, flag], pending: Vec::new() });
                    view.real.map(|real| (real, true))
                }
                None => {
                    state.buttons.insert(handle, Button { parent: None, real: None, made: [parent, flag], pending: Vec::new() });
                    state.latest.and_then(|latest| state.views.get(&latest)).and_then(|view| view.real).map(|_| (parent, false))
                }
            };
            (handle, real_parent)
        })?;

        match real_parent {
            Some((parent, attached)) => {
                let real = env.call_int(activity, method, &[Value { int: parent }, Value { int: flag }]).unwrap_or(0);
                if real == 0 {
                    log::warn(&format!("offline: a real button for view parent {parent} could not be made"));
                } else {
                    with_state("adopting a button", |state| state.adopt(handle, real));
                    replay(env, activity, java, handle, real);
                    log::info(&format!("offline: button {handle} is real ({real}), {}", if attached { "attached to a shown page" } else { "beside a shown page" }));
                }
            }
            None => log::info(&format!("offline: button {handle} stands alone (parent {parent}); it is pressed at the next frame")),
        }
        return Some(handle);
    }

    if is(&java.sizes, method) {
        let (handle, image) = unsafe { (args.int(), args.object()) };
        let real = with_state("measuring a button", |state| state.owns(handle).then(|| state.real_of(handle)))??;
        return match real {
            Some(real) => env.call_int(activity, method, &[Value { int: real }, Value { object: image }]),
            None => Some(IMAGE_SIZE),
        };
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

pub(crate) fn bool_call(env: Env, activity: Object, method: Method, mut args: Args) -> Option<u8> {
    let java = java(method)?;
    let truth = if is(&java.truths, method) {
        1
    } else if java.can_go_back.0 == method {
        0
    } else {
        return None;
    };

    let handle = unsafe { args.int() };
    let real = with_state("asking about a view", |state| state.owns(handle).then(|| state.real_of(handle)))??;
    match real {
        Some(real) => env.call_boolean(activity, method, &[Value { int: real }]),
        None => Some(truth),
    }
}

pub(crate) fn object_call(env: Env, activity: Object, method: Method, mut args: Args) -> Option<Object> {
    let java = java(method)?;
    if java.get_url.0 != method {
        return None;
    }

    let handle = unsafe { args.int() };
    let (url, real) = with_state("reading a view's URL", |state| state.views.get(&handle).map(|view| (view.url.clone().unwrap_or_default(), view.real)))??;
    match real {
        Some(real) => env.call_object(activity, method, &[Value { int: real }]),
        None => Some(env.string(&url)),
    }
}

pub(crate) fn void_call(env: Env, activity: Object, method: Method, mut args: Args) -> bool {
    let Some(java) = java(method) else {
        return false;
    };

    if java.set_url.0 == method || java.set_url_with_cookies.0 == method {
        let (handle, url) = unsafe { (args.int(), args.object()) };
        let cookies = (java.set_url_with_cookies.0 == method).then(|| unsafe { args.object() });
        let Some(text) = env.read_string(url) else {
            return false;
        };
        if shown(&text) {
            return show(env, activity, java, method, Load { handle, url, cookies, text, batches: Vec::new() });
        }
        if let Some(Rendered { url: local, batches }) = gacha::page(&text).or_else(|| stage::page(&text)).or_else(|| agenda::page(&text)).or_else(|| news::page(&text)) {
            let url = env.string(&local);
            if !url.is_null() {
                return show(env, activity, java, java.set_url.0, Load { handle, url, cookies: None, text: local, batches });
            }
        }
        return with_state("loading a page", |state| open(state, handle, text)).unwrap_or(false);
    }

    if let Some(at) = java.with_view.iter().position(|id| id.0 == method) {
        let handle = unsafe { args.int() };
        let real = with_state("touching a view", |state| {
            if !state.owns(handle) {
                return None;
            }
            let real = state.real_of(handle);
            if at == 0 {
                state.forget(handle);
            }
            Some(real)
        })
        .flatten();
        return match real {
            None => false,
            Some(None) => {
                let replay = match WITH_VIEW[at].2 {
                    Shape::Handle => None,
                    Shape::HandleInts(count) => Some(Replay { at, ints: (0..count).map(|_| unsafe { args.int() }).collect(), text: None, tail: None }),
                    Shape::HandleBool | Shape::HandleInt => Some(Replay { at, ints: vec![unsafe { args.int() }], text: None, tail: None }),
                    Shape::HandleString => Some(Replay { at, ints: Vec::new(), text: env.read_string(unsafe { args.object() }), tail: None }),
                    Shape::HandleStringInt => Some(Replay { at, ints: Vec::new(), text: env.read_string(unsafe { args.object() }), tail: Some(unsafe { args.int() }) }),
                };
                if let Some(replay) = replay {
                    with_state("remembering a call for later", |state| {
                        if let Some(view) = state.views.get_mut(&handle) {
                            view.pending.push(replay);
                        } else if let Some(button) = state.buttons.get_mut(&handle) {
                            button.pending.push(replay);
                        }
                    });
                }
                true
            }
            Some(Some(real)) => {
                let mut values = vec![Value { int: real }];
                match WITH_VIEW[at].2 {
                    Shape::Handle => {}
                    Shape::HandleInts(count) => values.extend((0..count).map(|_| Value { int: unsafe { args.int() } })),
                    Shape::HandleBool | Shape::HandleInt => values.push(Value { int: unsafe { args.int() } }),
                    Shape::HandleString => values.push(Value { object: unsafe { args.object() } }),
                    Shape::HandleStringInt => {
                        values.push(Value { object: unsafe { args.object() } });
                        values.push(Value { int: unsafe { args.int() } });
                    }
                }
                env.call_void(activity, method, &values);
                true
            }
        };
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

struct Load {
    handle: i32,
    url: Object,
    cookies: Option<Object>,
    text: String,
    batches: Vec<String>,
}

fn show(env: Env, activity: Object, java: &Java, method: Method, load: Load) -> bool {
    let Load { handle, url, cookies, text, batches } = load;
    let Some((made, real)) = with_state("showing a page", |state| state.views.get(&handle).map(|view| (view.made, view.real))).flatten() else {
        return false;
    };

    let real = match real {
        Some(real) => real,
        None => {
            let values: Vec<Value> = made.iter().map(|&int| Value { int }).collect();
            let Some(real) = env.call_int(activity, java.new_view.0, &values).filter(|real| *real != 0) else {
                log::warn(&format!("offline: a real view for {text} could not be made; the page is closed instead"));
                return with_state("loading a page", |state| open(state, handle, text)).unwrap_or(false);
            };
            with_state("adopting a view", |state| state.adopt(handle, real));
            replay(env, activity, java, handle, real);
            let orphans: Vec<(i32, [i32; 2])> = with_state("finding the page's buttons", |state| {
                state.buttons.iter().filter(|(button, data)| **button > handle && data.parent.is_none() && data.real.is_none()).map(|(button, data)| (*button, data.made)).collect()
            })
            .unwrap_or_default();
            for (button, made) in orphans {
                match env.call_int(activity, java.new_button.0, &[Value { int: made[0] }, Value { int: made[1] }]).filter(|real| *real != 0) {
                    Some(real_button) => {
                        with_state("adopting a button", |state| state.adopt(button, real_button));
                        replay(env, activity, java, button, real_button);
                        log::info(&format!("offline: button {button} is real ({real_button}), beside the shown page"));
                    }
                    None => log::warn(&format!("offline: a real button for the shown page could not be made ({button})")),
                }
            }
            real
        }
    };

    let deferred = !batches.is_empty() && keep(env, activity);
    with_state("noting a page's pictures", |state| {
        if let Some(view) = state.views.get_mut(&handle) {
            view.pictures = deferred.then_some(Pictures { batches, next: 0, ready: false });
        }
    });

    let mut values = vec![Value { int: real }, Value { object: url }];
    if let Some(cookies) = cookies {
        values.push(Value { object: cookies });
    }
    env.call_void(activity, method, &values);
    with_state("noting a shown page", |state| {
        if let Some(view) = state.views.get_mut(&handle) {
            view.url = Some(text.clone());
        }
    });
    let shown_as = text.split_once(",").filter(|(head, _)| head.starts_with("data:")).map_or(text.as_str(), |(head, _)| head);
    log::info(&format!("offline: page {shown_as} is shown in a real view ({real}) for WebView {handle}"));
    true
}

fn keep(env: Env, activity: Object) -> bool {
    let known = with_state("checking the kept activity", |state| state.activity).flatten();
    if known.is_some_and(|known| env.same(known.0, activity)) {
        return true;
    }

    let Some(global) = env.global(activity) else {
        log::warn("offline: the activity could not be kept; the page shows without its pictures");
        return false;
    };

    let old = with_state("keeping the activity", |state| state.activity.replace(global)).flatten();
    if let Some(old) = old {
        env.delete_global(old.0);
    }
    true
}

fn loaded(_: Env, handle: i32) {
    with_state("noting a finished page", |state| {
        if let Some(pictures) = state.views.get_mut(&handle).and_then(|view| view.pictures.as_mut()) {
            pictures.ready = true;
            pictures.next = 0;
        }
    });
}

fn send(env: Env, java: &Java) {
    let waiting = with_state("looking for picture batches", |state| state.activity.is_some() && state.views.values().any(|view| view.pictures.as_ref().is_some_and(Pictures::waiting))).unwrap_or(false);
    if !waiting {
        return;
    }

    if !env.push_frame(FRAME) {
        log::error("offline: no room for local references sending a page its pictures");
        return;
    }

    let batch = with_state("taking a picture batch", |state| {
        let activity = state.activity?;
        state.views.iter_mut().find_map(|(&handle, view)| {
            let real = view.real?;
            let pictures = view.pictures.as_mut().filter(|pictures| pictures.waiting())?;
            let script = env.string(pictures.batches.get(pictures.next)?);
            pictures.next += 1;
            let done = (pictures.next == pictures.batches.len()).then_some(pictures.next);
            Some((activity, handle, real, script, done))
        })
    })
    .flatten();

    if let Some((activity, handle, real, script, done)) = batch {
        if script.is_null() || !env.call_void(activity.0, java.eval.0, &[Value { int: real }, Value { object: script }]) {
            log::warn(&format!("offline: a picture batch could not be sent to WebView {handle}"));
        } else if let Some(count) = done {
            log::info(&format!("offline: all {count} picture batches sent to WebView {handle}"));
        }
    }

    env.pop_frame();
}

fn open(state: &mut State, handle: i32, url: String) -> bool {
    let Some(view) = state.views.get_mut(&handle) else {
        return false;
    };

    let answer = if url.contains(CLUB) && url.contains(GOLD_PASS) {
        CLUB_FLIP.store(true, Ordering::Release);
        log::info(&format!("offline: Gold Pass page in WebView {handle} buys or renews the club and is closed without loading"));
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
                        view.stubborn = consumed == 0;
                    }
                });
            }
            Action::Dismiss { alert } => {
                log::info(&format!("offline: alert {alert} is dismissed"));
                unsafe { (java.on_alert)(env.raw(), class, alert, OK) };
            }
        }

        env.pop_frame();
    }

    let presses: Vec<i32> = with_state("collecting buttons to press", |state| {
        let mut presses: Vec<i32> = state.buttons.iter().filter(|(_, button)| button.parent.is_none() && button.real.is_none()).map(|(handle, _)| *handle).collect();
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

    send(env, java);
}

fn replay(env: Env, activity: Object, java: &Java, handle: i32, real: i32) {
    let pending = with_state("taking the remembered calls", |state| {
        state.views.get_mut(&handle).map(|view| mem::take(&mut view.pending)).or_else(|| state.buttons.get_mut(&handle).map(|button| mem::take(&mut button.pending)))
    })
    .flatten()
    .unwrap_or_default();

    for call in pending {
        if !env.push_frame(FRAME) {
            return;
        }
        let mut values = vec![Value { int: real }];
        values.extend(call.ints.iter().map(|&int| Value { int }));
        if let Some(text) = &call.text {
            values.push(Value { object: env.string(text) });
        }
        if let Some(tail) = call.tail {
            values.push(Value { int: tail });
        }
        env.call_void(activity, java.with_view[call.at].0, &values);
        env.pop_frame();
    }
}

fn fake_of(handle: i32) -> i32 {
    with_state("translating a handle", |state| state.fakes.get(&handle).copied()).flatten().unwrap_or(handle)
}
