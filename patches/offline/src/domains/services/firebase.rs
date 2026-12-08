use std::ffi::CStr;

use proxy::{
    jni::{Env, Value},
    log,
};

const APP: &CStr = c"com/google/firebase/FirebaseApp";
const ANALYTICS: &CStr = c"com/google/firebase/analytics/FirebaseAnalytics";
const MESSAGING: &CStr = c"com/google/firebase/messaging/FirebaseMessaging";
const FRAME: i32 = 16;
const OFF: Value = Value { int: 0 };

pub(crate) fn silence(env: Env) {
    if !env.push_frame(FRAME) {
        log::error("offline: no room for local references; Firebase Analytics and Cloud Messaging stay on");
        return;
    }

    if analytics(env).is_some() {
        log::info("offline: Firebase Analytics collection is off and its unsent data is cleared");
    } else {
        log::error(&format!("offline: Firebase Analytics collection could not be switched off ({}); with Google Play services its events still reach Google", reason(env)));
    }

    if messaging(env).is_some() {
        log::info("offline: Firebase Cloud Messaging no longer registers this device");
    } else {
        log::error(&format!("offline: Firebase Cloud Messaging could not be switched off ({}); with Google Play services this device can still be registered for push messages", reason(env)));
    }

    env.pop_frame();
}

fn analytics(env: Env) -> Option<()> {
    let app_class = env.find_class(APP)?;
    let get_app = env.static_method(app_class, c"getInstance", c"()Lcom/google/firebase/FirebaseApp;")?;
    let app = env.call_static_object(app_class, get_app, &[])?;
    let get_context = env.method(app_class, c"getApplicationContext", c"()Landroid/content/Context;")?;
    let context = env.call_object(app, get_context, &[])?;

    let class = env.find_class(ANALYTICS)?;
    let get = env.static_method(class, c"getInstance", c"(Landroid/content/Context;)Lcom/google/firebase/analytics/FirebaseAnalytics;")?;
    let analytics = env.call_static_object(class, get, &[Value { object: context }])?;
    let collect = env.method(class, c"setAnalyticsCollectionEnabled", c"(Z)V")?;
    let reset = env.method(class, c"resetAnalyticsData", c"()V")?;

    (env.call_void(analytics, collect, &[OFF]) && env.call_void(analytics, reset, &[])).then_some(())
}

fn messaging(env: Env) -> Option<()> {
    let class = env.find_class(MESSAGING)?;
    let get = env.static_method(class, c"getInstance", c"()Lcom/google/firebase/messaging/FirebaseMessaging;")?;
    let messaging = env.call_static_object(class, get, &[])?;
    let auto_init = env.method(class, c"setAutoInitEnabled", c"(Z)V")?;

    env.call_void(messaging, auto_init, &[OFF]).then_some(())
}

fn reason(env: Env) -> String {
    env.failure().unwrap_or_else(|| String::from("no Java exception"))
}
