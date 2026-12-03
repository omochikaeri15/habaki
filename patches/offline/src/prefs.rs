use std::{ptr, sync::OnceLock};

use proxy::log;

use super::{
    jni::{Env, Method, Object, Shared, Value},
    varargs::Args,
};

const COOLDOWN: &str = "localizationSelect";
const NUMBERS: &[(&str, i32)] = &[("birthday_state", 1), ("limitAdTracking", 2), ("gdpr_adid", 1), ("gdpr_iid", 1), ("gdpr_privacy", 1)];
const TRUTHS: &[&str] = &["agreement_accepted"];

struct Methods {
    get_int: Shared,
    get_boolean: Shared,
}

static METHODS: OnceLock<Methods> = OnceLock::new();

pub(crate) fn attach(env: Env, activity: Object) {
    METHODS.get_or_init(|| {
        resolve(env, activity).unwrap_or_else(|| {
            log::warn("offline: SharedPreferences.getInt and getBoolean could not be resolved; the language cooldown and the consent flow stay");
            Methods { get_int: Shared(ptr::null_mut()), get_boolean: Shared(ptr::null_mut()) }
        })
    });
}

fn resolve(env: Env, activity: Object) -> Option<Methods> {
    if !env.push_frame(4) {
        return None;
    }

    let methods = find(env, activity);
    env.pop_frame();
    methods
}

fn find(env: Env, activity: Object) -> Option<Methods> {
    let get_preferences = env.method(env.class_of(activity)?, c"getPreferences", c"(I)Landroid/content/SharedPreferences;")?;
    let preferences = env.call_object(activity, get_preferences, &[Value { int: 0 }])?;
    let class = env.class_of(preferences)?;

    Some(Methods { get_int: Shared(env.method(class, c"getInt", c"(Ljava/lang/String;I)I")?), get_boolean: Shared(env.method(class, c"getBoolean", c"(Ljava/lang/String;Z)Z")?) })
}

pub(crate) fn watched(method: Method) -> bool {
    !method.is_null() && METHODS.get().is_some_and(|known| known.get_int.0 == method)
}

pub(crate) fn answer(env: Env, mut args: Args) -> Option<i32> {
    let (key, default) = unsafe { (args.object(), args.int()) };
    let key = env.read_string(key)?;

    if key.starts_with(COOLDOWN) {
        return Some(default);
    }

    NUMBERS.iter().find(|(name, _)| *name == key).map(|&(name, value)| {
        log::info(&format!("offline: preference {name} answered as {value}"));
        value
    })
}

pub(crate) fn answer_boolean(env: Env, method: Method, mut args: Args) -> Option<u8> {
    if method.is_null() || METHODS.get().is_none_or(|known| known.get_boolean.0 != method) {
        return None;
    }

    let key = env.read_string(unsafe { args.object() })?;
    TRUTHS.contains(&key.as_str()).then(|| {
        log::info(&format!("offline: preference {key} answered as true"));
        1
    })
}
