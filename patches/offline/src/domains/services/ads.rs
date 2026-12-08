use std::{
    collections::VecDeque,
    ffi::{CStr, c_void},
    mem, ptr,
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

use proxy::{jni::{Env, Method, Object, Shared}, log};

use crate::common::boost::{self, Switch};

const AD_INFO: &str = r#"{"adNetwork":"offline","auctionId":"offline"}"#;
const NETWORK: &str = "offline";
const FRAME: i32 = 4;

type Plain = unsafe extern "C" fn(*mut c_void, Object);
type Callback = unsafe extern "C" fn(*mut c_void, Object, Object);

#[derive(Clone, Copy)]
enum Event {
    Initialized,
    Ready,
    Opened,
    Rewarded,
    Closed,
}

const INITIALIZE: &[Event] = &[Event::Initialized];
const LOAD: &[Event] = &[Event::Ready];
const SHOW: &[Event] = &[Event::Opened, Event::Rewarded, Event::Closed];
const NOTHING: &[Event] = &[];
const WITHHELD: &[Event] = &[Event::Opened, Event::Closed];

struct Ads {
    init: Shared,
    load: Shared,
    show: Shared,
    available: Shared,
    on_initialized: Plain,
    on_ready: Callback,
    on_opened: Callback,
    on_rewarded: Callback,
    on_closed: Callback,
}

static ADS: OnceLock<Ads> = OnceLock::new();
static EVENTS: Mutex<VecDeque<Event>> = Mutex::new(VecDeque::new());
static GRANTED: AtomicBool = AtomicBool::new(false);

pub(crate) fn resolve(env: Env, activity: Object) {
    let Some(ads) = find(env, activity) else {
        log::warn("offline: the rewarded ad calls could not be resolved; ads stay unavailable");
        return;
    };

    if ADS.set(ads).is_err() {
        log::warn("offline: the rewarded ad calls were resolved twice");
    }
}

fn find(env: Env, activity: Object) -> Option<Ads> {
    Some(Ads {
        init: Shared(env.method(activity, c"ironsourceInit", c"(Ljava/lang/String;Ljava/lang/String;)V")?),
        load: Shared(env.method(activity, c"ironsourceLoadRewardedVideo", c"()V")?),
        show: Shared(env.method(activity, c"ironsourceShow", c"(Ljava/lang/String;)V")?),
        available: Shared(env.method(activity, c"ironsourceIsAvailable", c"()Z")?),
        on_initialized: unsafe { mem::transmute::<*mut c_void, Plain>(game(c"Java_jp_co_ponos_battlecats_IronSourceImplementation_onInitializationComplete")?) },
        on_ready: unsafe { mem::transmute::<*mut c_void, Callback>(game(c"Java_jp_co_ponos_battlecats_IronSourceImplementation_onAdReady")?) },
        on_opened: unsafe { mem::transmute::<*mut c_void, Callback>(game(c"Java_jp_co_ponos_battlecats_IronSourceImplementation_onAdOpened")?) },
        on_rewarded: unsafe { mem::transmute::<*mut c_void, Callback>(game(c"Java_jp_co_ponos_battlecats_IronSourceImplementation_onAdRewarded")?) },
        on_closed: unsafe { mem::transmute::<*mut c_void, Callback>(game(c"Java_jp_co_ponos_battlecats_IronSourceImplementation_onAdClosed")?) },
    })
}

fn game(name: &CStr) -> Option<*mut c_void> {
    proxy::original(name).map(|symbol| symbol.as_ptr())
}

pub(crate) fn available(method: Method) -> Option<u8> {
    ADS.get().filter(|ads| !method.is_null() && ads.available.0 == method).map(|_| u8::from(boost::on(Switch::Ad)))
}

pub(crate) fn answer(env: Env, method: Method) -> bool {
    let Some(ads) = ADS.get().filter(|_| !method.is_null()) else {
        return false;
    };

    let rewarded = boost::on(Switch::Ad);
    let (load, show) = if rewarded { (LOAD, SHOW) } else { (NOTHING, WITHHELD) };
    let Some(events) = [(ads.init, INITIALIZE), (ads.load, load), (ads.show, show)].into_iter().find_map(|(id, events)| (id.0 == method).then_some(events)) else {
        return false;
    };

    if ads.show.0 == method {
        log::info(if rewarded { "offline: rewarded ad granted without showing one" } else { "offline: ad rewards are off in boost.tsv; the ad closes without one" });
        for &event in events {
            deliver(ads, env, event);
        }
        GRANTED.store(rewarded, Ordering::Release);
        return true;
    }

    let Ok(mut queue) = EVENTS.lock() else {
        log::error("offline: the ad event queue is poisoned");
        return true;
    };

    queue.extend(events);
    true
}

pub(crate) fn granted() -> bool {
    GRANTED.swap(false, Ordering::AcqRel)
}

pub(crate) fn drain(env: Env) {
    let Some(ads) = ADS.get() else {
        return;
    };

    let events: Vec<Event> = EVENTS.lock().map(|mut queue| queue.drain(..).collect()).unwrap_or_default();

    for event in events {
        deliver(ads, env, event);
    }
}

fn deliver(ads: &Ads, env: Env, event: Event) {
    if !env.push_frame(FRAME) {
        log::error("offline: no room for local references delivering an ad event");
        return;
    }

    match event {
        Event::Initialized => unsafe { (ads.on_initialized)(env.raw(), ptr::null_mut()) },
        Event::Ready => call(env, ads.on_ready, AD_INFO),
        Event::Opened => call(env, ads.on_opened, AD_INFO),
        Event::Rewarded => call(env, ads.on_rewarded, NETWORK),
        Event::Closed => call(env, ads.on_closed, AD_INFO),
    }

    env.pop_frame();
}

fn call(env: Env, callback: Callback, text: &str) {
    let text = env.string(text);

    if text.is_null() {
        log::error("offline: an ad event's text could not be made");
        return;
    }

    unsafe { callback(env.raw(), ptr::null_mut(), text) };
}
