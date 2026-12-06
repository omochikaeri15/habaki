use std::sync::OnceLock;

use proxy::{
    jni::{Env, Method, Object, Shared},
    log,
};

struct Billing {
    ready: Option<Shared>,
    buy: [Option<Shared>; 2],
}

static BILLING: OnceLock<Billing> = OnceLock::new();

pub(crate) fn resolve(env: Env, activity: Object) {
    let ready = env.method(activity, c"iapReady", c"()Z");
    if ready.is_none() {
        log::error("offline: MyActivity.iapReady could not be resolved; on a device with Google Play the game may reach real billing");
    }

    let buy = [
        env.method(activity, c"iapBuy", c"(Ljava/lang/String;Ljava/lang/String;)V"),
        env.method(activity, c"iapBuy", c"(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"),
    ];
    if buy.iter().any(Option::is_none) {
        log::warn("offline: a MyActivity.iapBuy overload could not be resolved; it cannot be blocked");
    }

    let billing = Billing { ready: ready.map(Shared), buy: buy.map(|method| method.map(Shared)) };
    if BILLING.set(billing).is_err() {
        log::warn("offline: MyActivity's billing methods were resolved twice");
    }
}

pub(crate) fn ready(method: Method) -> Option<u8> {
    BILLING.get().and_then(|billing| billing.ready.as_ref()).filter(|ready| !method.is_null() && ready.0 == method).map(|_| 0)
}

pub(crate) fn blocks(method: Method) -> bool {
    let blocked = !method.is_null() && BILLING.get().is_some_and(|billing| billing.buy.iter().flatten().any(|buy| buy.0 == method));
    if blocked {
        log::error("offline: MyActivity.iapBuy was called and is blocked; no purchase starts");
    }
    blocked
}
