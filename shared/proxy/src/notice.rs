use std::{
    ffi::{CStr, CString, c_void},
    mem, ptr,
    sync::OnceLock,
    thread,
    time::Duration,
};

use super::{
    jni::{Env, Method, Object, Shared, Value, Vm},
    log, original,
};

pub(super) const UNSUPPORTED: &str = "This game version isn't supported";
pub(super) const UNREADABLE: &str = "This game's version couldn't be read";
pub(super) const FAILED: &str = "It couldn't be applied to this game";
pub(super) const TRANSLATION: &str = "ARM Translation Detected";
pub(super) const TRANSLATED: &str = "This device runs the game's ARM code through a translation layer, where the game freezes while loading";
pub(super) const CANNOT_START: &str = "The game can't start on this device";
pub(super) const UNPATCHED: &str = "Running the game without its patches";

const STOPPED: &str = "The game can't run without it";
const SKIPPED: &str = "Running the game without it";
const CLOSE: &str = "Close";
const OK: &str = "OK";

const ACTIVITY: &CStr = c"jp/co/ponos/battlecats/MyActivity";
const GAME_INIT: &CStr = c"Java_jp_co_ponos_battlecats_MyActivity_sysInit";
const INIT: &[u8] = b"sysInit";
const NATIVE: i32 = 0x100;
const BUILDER: &CStr = c"android/app/AlertDialog$Builder";
const TEXT_SETTER: &CStr = c"(Ljava/lang/CharSequence;)Landroid/app/AlertDialog$Builder;";
const WATCH: Duration = Duration::from_millis(250);

type Init = unsafe extern "C" fn(*mut c_void, Object, Object);
type Idle = extern "C" fn() -> i64;

struct Notice {
    vm: Vm,
    title: String,
    message: String,
    stop: bool,
    game: Option<Init>,
}

struct Reflect {
    modifiers: Method,
    name: Method,
    parameters: Method,
    returns: Method,
    type_name: Method,
}

static NOTICE: OnceLock<Notice> = OnceLock::new();

pub(super) fn stop(vm: *mut c_void, title: &str, reason: &str, outcome: Option<&str>, details: &[String]) -> bool {
    let shown = publish(Notice { vm: Vm::new(vm), title: title.to_owned(), message: message(reason, outcome.unwrap_or(STOPPED), details), stop: true, game: None });

    if !shown {
        log::error("the notice could not be set up, so the game stops without one");
    }

    shown
}

pub(super) fn warn(vm: *mut c_void, title: &str, reason: &str, outcome: Option<&str>, details: &[String]) {
    let Some(game) = original(GAME_INIT) else {
        log::warn("the game's activity start could not be found; the game runs without a notice");
        return;
    };

    let game = unsafe { mem::transmute::<*mut c_void, Init>(game.as_ptr()) };

    if !publish(Notice { vm: Vm::new(vm), title: title.to_owned(), message: message(reason, outcome.unwrap_or(SKIPPED), details), stop: false, game: Some(game) }) {
        log::warn("the notice could not be set up; the game runs without one");
    }
}

fn message(reason: &str, outcome: &str, details: &[String]) -> String {
    let text = format!("{reason}\n{outcome}");

    if details.is_empty() { text } else { format!("{text}\n\n{}", details.join("\n")) }
}

fn publish(notice: Notice) -> bool {
    let Some(env) = notice.vm.env() else {
        return false;
    };

    let every = notice.stop;

    if NOTICE.set(notice).is_err() || !env.push_frame(32) {
        return false;
    }

    let registered = env.find_class(ACTIVITY).is_some_and(|class| register(env, class, every));
    env.pop_frame();
    registered
}

fn register(env: Env, class: Object, every: bool) -> bool {
    let Some(natives) = natives(env, class) else {
        return false;
    };

    let mut started = false;

    for (name, signature) in &natives {
        let init = name.to_bytes() == INIT;

        if !init && !every {
            continue;
        }

        let function = if init { starting as Init as *const c_void } else { idle as Idle as *const c_void };
        let done = env.register_native(class, name, signature, function);
        started |= init && done;

        if !done {
            log::warn(&format!("the game's native {} could not be replaced", name.to_string_lossy()));
        }
    }

    started
}

fn natives(env: Env, class: Object) -> Option<Vec<(CString, CString)>> {
    let class_type = env.find_class(c"java/lang/Class")?;
    let method_type = env.find_class(c"java/lang/reflect/Method")?;
    let declared = env.method(class_type, c"getDeclaredMethods", c"()[Ljava/lang/reflect/Method;")?;
    let reflect = Reflect {
        modifiers: env.method(method_type, c"getModifiers", c"()I")?,
        name: env.method(method_type, c"getName", c"()Ljava/lang/String;")?,
        parameters: env.method(method_type, c"getParameterTypes", c"()[Ljava/lang/Class;")?,
        returns: env.method(method_type, c"getReturnType", c"()Ljava/lang/Class;")?,
        type_name: env.method(class_type, c"getName", c"()Ljava/lang/String;")?,
    };
    let methods = env.call_object(class, declared, &[])?;

    let natives = (0..env.array_length(methods))
        .filter_map(|index| {
            if !env.push_frame(32) {
                return None;
            }

            let native = native(env, &reflect, methods, index);
            env.pop_frame();
            native
        })
        .collect();

    Some(natives)
}

fn native(env: Env, reflect: &Reflect, methods: Object, index: i32) -> Option<(CString, CString)> {
    let method = env.array_element(methods, index)?;

    if env.call_int(method, reflect.modifiers, &[])? & NATIVE == 0 {
        return None;
    }

    let type_name = |class: Object| env.call_object(class, reflect.type_name, &[]).and_then(|name| env.read_string(name)).map(|name| descriptor(&name));
    let name = env.read_string(env.call_object(method, reflect.name, &[])?)?;
    let parameters = env.call_object(method, reflect.parameters, &[])?;
    let arguments = (0..env.array_length(parameters)).map(|index| env.array_element(parameters, index).and_then(type_name)).collect::<Option<String>>()?;
    let returns = type_name(env.call_object(method, reflect.returns, &[])?)?;

    Some((CString::new(name).ok()?, CString::new(format!("({arguments}){returns}")).ok()?))
}

fn descriptor(name: &str) -> String {
    let primitive = match name {
        "void" => "V",
        "boolean" => "Z",
        "byte" => "B",
        "char" => "C",
        "short" => "S",
        "int" => "I",
        "long" => "J",
        "float" => "F",
        "double" => "D",
        _ if name.starts_with('[') => return name.replace('.', "/"),
        _ => return format!("L{};", name.replace('.', "/")),
    };

    primitive.to_owned()
}

extern "C" fn idle() -> i64 {
    0
}

unsafe extern "C" fn starting(raw: *mut c_void, class: Object, activity: Object) {
    let Some(notice) = NOTICE.get() else {
        return;
    };

    if let Some(game) = notice.game {
        unsafe { game(raw, class, activity) };
    }

    let env = Env::new(raw);
    let shown = env.push_frame(16) && {
        let shown = show(env, activity, notice).is_some_and(|dialog| !notice.stop || watch(env, notice.vm, dialog, activity));
        env.pop_frame();
        shown
    };

    if !shown {
        log::error("the notice could not be shown");

        if notice.stop {
            unsafe { libc::_exit(1) };
        }
    }
}

fn show(env: Env, activity: Object, notice: &Notice) -> Option<Object> {
    let class = env.find_class(BUILDER)?;
    let builder = env.new_object(class, env.method(class, c"<init>", c"(Landroid/content/Context;)V")?, &[Value { object: activity }])?;
    let button = if notice.stop { CLOSE } else { OK };

    env.call_object(builder, env.method(class, c"setTitle", TEXT_SETTER)?, &[Value { object: env.string(&notice.title) }])?;
    env.call_object(builder, env.method(class, c"setMessage", TEXT_SETTER)?, &[Value { object: env.string(&notice.message) }])?;
    env.call_object(builder, env.method(class, c"setCancelable", c"(Z)Landroid/app/AlertDialog$Builder;")?, &[Value { int: i32::from(!notice.stop) }])?;
    env.call_object(
        builder,
        env.method(class, c"setPositiveButton", c"(Ljava/lang/CharSequence;Landroid/content/DialogInterface$OnClickListener;)Landroid/app/AlertDialog$Builder;")?,
        &[Value { object: env.string(button) }, Value { object: ptr::null_mut() }],
    )?;
    env.call_object(builder, env.method(class, c"show", c"()Landroid/app/AlertDialog;")?, &[])
}

fn watch(env: Env, vm: Vm, dialog: Object, activity: Object) -> bool {
    let (Some(dialog), Some(activity)) = (env.global(dialog), env.global(activity)) else {
        return false;
    };

    thread::Builder::new().name("notice".into()).spawn(move || close(vm, dialog, activity)).is_ok()
}

fn close(vm: Vm, dialog: Shared, activity: Shared) {
    let Some(env) = vm.attach() else {
        log::error("the notice's watcher has no JNI environment, so the game closes now");
        unsafe { libc::_exit(1) };
    };

    let showing = env.class_of(dialog.0).and_then(|class| env.method(class, c"isShowing", c"()Z"));
    let finish = env.class_of(activity.0).and_then(|class| env.method(class, c"finishAndRemoveTask", c"()V"));

    while showing.and_then(|method| env.call_boolean(dialog.0, method, &[])).is_some_and(|shown| shown != 0) {
        thread::sleep(WATCH);
    }

    if let Some(finish) = finish {
        env.call_void(activity.0, finish, &[]);
    }

    unsafe { libc::_exit(0) };
}
