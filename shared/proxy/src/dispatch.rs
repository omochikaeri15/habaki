use std::{
    ffi::{CStr, c_void},
    mem,
    sync::{
        OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
};

use super::{
    jni::{Env, Object},
    log, original,
};

const ROOM: usize = 8;

pub type Translate = fn(i32) -> i32;
pub type Filter = fn(Env, i32, &str) -> bool;
pub type Finished = fn(Env, i32);
pub type Frame = fn(Env, Object);

type OnFilter = unsafe extern "C" fn(*mut c_void, Object, i32, Object) -> u8;
type OnResult = unsafe extern "C" fn(*mut c_void, Object, i32, Object, u8);
type OnEval = unsafe extern "C" fn(*mut c_void, Object, i32, Object, i32, u8);
type OnButton = unsafe extern "C" fn(*mut c_void, Object, i32);
type UpdateDraw = unsafe extern "C" fn(*mut c_void, Object);

struct Game {
    filter: OnFilter,
    result: OnResult,
    eval: OnEval,
    button: OnButton,
    draw: UpdateDraw,
}

pub(super) struct Slots([AtomicUsize; ROOM]);

impl Slots {
    pub(super) const fn new() -> Self {
        Self([const { AtomicUsize::new(0) }; ROOM])
    }

    pub(super) fn add(&self, handler: usize, what: &str) -> bool {
        let added = self.0.iter().any(|slot| slot.compare_exchange(0, handler, Ordering::AcqRel, Ordering::Acquire).is_ok());
        if !added {
            log::error(&format!("no room for another {what}; it is left out"));
        }
        added
    }

    pub(super) fn each(&self) -> impl Iterator<Item = usize> + '_ {
        self.0.iter().map(|slot| slot.load(Ordering::Acquire)).take_while(|&handler| handler != 0)
    }
}

static GAME: OnceLock<Option<Game>> = OnceLock::new();
static TRANSLATORS: Slots = Slots::new();
static FILTERS: Slots = Slots::new();
static FINISHED: Slots = Slots::new();
static BEFORE: Slots = Slots::new();
static AFTER: Slots = Slots::new();

pub fn translate(handler: Translate) -> bool {
    TRANSLATORS.add(handler as usize, "web view handle translator")
}

pub fn filter(handler: Filter) -> bool {
    FILTERS.add(handler as usize, "web view link filter")
}

pub fn finished(handler: Finished) -> bool {
    FINISHED.add(handler as usize, "web view page handler")
}

pub fn before_frame(handler: Frame) -> bool {
    BEFORE.add(handler as usize, "frame handler")
}

pub fn after_frame(handler: Frame) -> bool {
    AFTER.add(handler as usize, "frame handler")
}

fn game() -> Option<&'static Game> {
    GAME.get_or_init(|| {
        let game = resolve();
        if game.is_none() {
            log::error("the game's web view and frame entry points could not be found; they do nothing");
        }
        game
    })
    .as_ref()
}

fn resolve() -> Option<Game> {
    let symbol = |name: &CStr| original(name).map(|symbol| symbol.as_ptr());

    Some(Game {
        filter: unsafe { mem::transmute::<*mut c_void, OnFilter>(symbol(c"Java_jp_co_ponos_battlecats_MyActivity_onWebViewFilter")?) },
        result: unsafe { mem::transmute::<*mut c_void, OnResult>(symbol(c"Java_jp_co_ponos_battlecats_MyActivity_onWebViewResult")?) },
        eval: unsafe { mem::transmute::<*mut c_void, OnEval>(symbol(c"Java_jp_co_ponos_battlecats_MyActivity_onWebViewEvalResult")?) },
        button: unsafe { mem::transmute::<*mut c_void, OnButton>(symbol(c"Java_jp_co_ponos_battlecats_MyActivity_onButtonClick")?) },
        draw: unsafe { mem::transmute::<*mut c_void, UpdateDraw>(symbol(c"Java_jp_co_ponos_battlecats_MyActivity_appUpdateDraw")?) },
    })
}

fn translated(handle: i32) -> i32 {
    TRANSLATORS.each().fold(handle, |handle, handler| unsafe { mem::transmute::<usize, Translate>(handler) }(handle))
}

fn filtered(env: Env, handle: i32, url: Object) -> bool {
    if FILTERS.each().next().is_none() {
        return false;
    }

    env.read_string(url).is_some_and(|text| FILTERS.each().any(|handler| unsafe { mem::transmute::<usize, Filter>(handler) }(env, handle, &text)))
}

fn frames(list: &Slots, env: Env, class: Object) {
    for handler in list.each() {
        let handler = unsafe { mem::transmute::<usize, Frame>(handler) };
        handler(env, class);
    }
}

#[unsafe(no_mangle)]
extern "C" fn Java_jp_co_ponos_battlecats_MyActivity_onWebViewFilter(env: *mut c_void, class: Object, handle: i32, url: Object) -> u8 {
    let handle = translated(handle);

    if filtered(Env::new(env), handle, url) {
        return 1;
    }

    game().map_or(0, |game| unsafe { (game.filter)(env, class, handle, url) })
}

#[unsafe(no_mangle)]
extern "C" fn Java_jp_co_ponos_battlecats_MyActivity_onWebViewResult(env: *mut c_void, class: Object, handle: i32, url: Object, ok: u8) {
    let handle = translated(handle);

    if let Some(game) = game() {
        unsafe { (game.result)(env, class, handle, url, ok) };
    }

    for handler in FINISHED.each() {
        let handler = unsafe { mem::transmute::<usize, Finished>(handler) };
        handler(Env::new(env), handle);
    }
}

#[unsafe(no_mangle)]
extern "C" fn Java_jp_co_ponos_battlecats_MyActivity_onWebViewEvalResult(env: *mut c_void, class: Object, handle: i32, text: Object, id: i32, ok: u8) {
    if let Some(game) = game() {
        unsafe { (game.eval)(env, class, translated(handle), text, id, ok) };
    }
}

#[unsafe(no_mangle)]
extern "C" fn Java_jp_co_ponos_battlecats_MyActivity_onButtonClick(env: *mut c_void, class: Object, handle: i32) {
    if let Some(game) = game() {
        unsafe { (game.button)(env, class, translated(handle)) };
    }
}

#[unsafe(no_mangle)]
extern "C" fn Java_jp_co_ponos_battlecats_MyActivity_appUpdateDraw(env: *mut c_void, class: Object) {
    frames(&BEFORE, Env::new(env), class);

    if let Some(game) = game() {
        unsafe { (game.draw)(env, class) };
    }

    frames(&AFTER, Env::new(env), class);
}
