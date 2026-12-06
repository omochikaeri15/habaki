use std::sync::OnceLock;

use proxy::{
    jni::{Env, Method, Object, Shared},
    log,
};

static SHOW: OnceLock<[Option<Shared>; 2]> = OnceLock::new();

pub(crate) fn resolve(env: Env, activity: Object) {
    let show = [
        env.method(activity, c"admobShow", c"(Ljava/lang/String;FZ)V"),
        env.method(activity, c"admobShow", c"(Ljava/lang/String;FZII)V"),
    ];
    if show.iter().any(Option::is_none) {
        log::error("offline: a MyActivity.admobShow overload could not be resolved; on a device with Google Play the main menu's banner ad can show");
    }

    if SHOW.set(show.map(|method| method.map(Shared))).is_err() {
        log::warn("offline: MyActivity.admobShow was resolved twice");
    }
}

pub(crate) fn blocks(method: Method) -> bool {
    let blocked = !method.is_null() && SHOW.get().is_some_and(|show| show.iter().flatten().any(|id| id.0 == method));
    if blocked {
        log::info("offline: the main menu's banner ad is not shown");
    }
    blocked
}
