use std::{ptr, sync::OnceLock};

use proxy::log;

use super::{
    jni::{Env, Method, Object, Shared, Value},
    varargs::Args,
};

const COOLDOWN: &str = "localizationSelect";

static GET_INT: OnceLock<Shared> = OnceLock::new();

pub(crate) fn attach(env: Env, activity: Object) {
    GET_INT.get_or_init(|| {
        Shared(resolve(env, activity).unwrap_or_else(|| {
            log::warn("offline: SharedPreferences.getInt could not be resolved; the language cooldown stays");
            ptr::null_mut()
        }))
    });
}

fn resolve(env: Env, activity: Object) -> Option<Method> {
    if !env.push_frame(4) {
        return None;
    }

    let method = get_int(env, activity);
    env.pop_frame();
    method
}

fn get_int(env: Env, activity: Object) -> Option<Method> {
    let get_preferences = env.method(env.class_of(activity)?, c"getPreferences", c"(I)Landroid/content/SharedPreferences;")?;
    let preferences = env.call_object(activity, get_preferences, &[Value { int: 0 }])?;
    env.method(env.class_of(preferences)?, c"getInt", c"(Ljava/lang/String;I)I")
}

pub(crate) fn watched(method: Method) -> bool {
    !method.is_null() && GET_INT.get().is_some_and(|known| known.0 == method)
}

pub(crate) fn answer(env: Env, mut args: Args) -> Option<i32> {
    let (key, default) = unsafe { (args.object(), args.int()) };
    env.read_string(key).filter(|key| key.starts_with(COOLDOWN)).map(|_| default)
}
