use std::sync::OnceLock;

use proxy::{jni::{Env, Method, Object, Shared}, log};

static AVAILABLE: OnceLock<Shared> = OnceLock::new();

pub(crate) fn resolve(env: Env, activity: Object) {
    let Some(method) = env.method(activity, c"isNetworkAvailable", c"()Z") else {
        log::warn("offline: MyActivity.isNetworkAvailable could not be resolved; without a connection the game skips its event downloads");
        return;
    };

    if AVAILABLE.set(Shared(method)).is_err() {
        log::warn("offline: MyActivity.isNetworkAvailable was resolved twice");
    }
}

pub(crate) fn answer(method: Method) -> Option<u8> {
    AVAILABLE.get().filter(|available| !method.is_null() && available.0 == method).map(|_| 1)
}
