use std::sync::{
    OnceLock,
    atomic::{AtomicBool, Ordering},
};

use proxy::{
    jni::{Env, Method, Object, Shared},
    log,
};

struct Billing {
    ready: Option<Shared>,
    buy: [Option<Shared>; 2],
    purchases: Option<Shared>,
}

static BILLING: OnceLock<Billing> = OnceLock::new();
static LISTED: AtomicBool = AtomicBool::new(false);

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

    let purchases = env.method(activity, c"iapPurchases", c"()V");
    if purchases.is_none() {
        log::warn("offline: MyActivity.iapPurchases could not be resolved; on a device with Google Play the game can read the account's real purchases");
    }

    let billing = Billing { ready: ready.map(Shared), buy: buy.map(|method| method.map(Shared)), purchases: purchases.map(Shared) };
    if BILLING.set(billing).is_err() {
        log::warn("offline: MyActivity's billing methods were resolved twice");
    }
}

pub(crate) fn ready(method: Method) -> Option<u8> {
    BILLING.get().and_then(|billing| billing.ready.as_ref()).filter(|ready| !method.is_null() && ready.0 == method).map(|_| 0)
}

pub(crate) fn blocks(method: Method) -> bool {
    let Some(billing) = BILLING.get().filter(|_| !method.is_null()) else {
        return false;
    };

    if billing.buy.iter().flatten().any(|buy| buy.0 == method) {
        log::error("offline: MyActivity.iapBuy was called and is blocked; no purchase starts");
        return true;
    }

    let listed = billing.purchases.is_some_and(|purchases| purchases.0 == method);
    if listed && !LISTED.swap(true, Ordering::Relaxed) {
        log::info("offline: MyActivity.iapPurchases is blocked; the game sees no purchases, as on a device without Google Play");
    }
    listed
}
