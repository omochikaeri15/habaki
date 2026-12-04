use std::{
    ffi::{CStr, c_void},
    mem, ptr,
    sync::atomic::{AtomicPtr, Ordering},
};

use proxy::{
    Build,
    jni::{CALL_INT_METHOD_V, Env, Method, Object, Vm},
    log,
    varargs::{Args, Raw},
};

const PREFERENCES: &CStr = c"android/app/SharedPreferencesImpl";
const GET_INT: &CStr = c"getInt";
const SIGNATURE: &CStr = c"(Ljava/lang/String;I)I";
const COOLDOWN: &str = "localizationSelect";

type CallIntMethodV = unsafe extern "C" fn(*mut c_void, Object, Method, Raw) -> i32;

static GET: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static ORIGINAL: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());

pub(crate) fn install(_: &Build, vm: *mut c_void) -> bool {
    let Some(env) = Vm::new(vm).env() else {
        log::error("polyglot: no JNI environment while loading; the language cooldown stays");
        return false;
    };

    if !env.push_frame(4) {
        log::error("polyglot: no room for local references while loading; the language cooldown stays");
        return false;
    }

    let method = env.find_class(PREFERENCES).and_then(|class| env.method(class, GET_INT, SIGNATURE));
    env.pop_frame();

    let Some(method) = method else {
        log::error("polyglot: SharedPreferences.getInt could not be resolved; the language cooldown stays");
        return false;
    };

    GET.store(method, Ordering::Release);
    env.swap(CALL_INT_METHOD_V, int_v as CallIntMethodV as *const c_void, &ORIGINAL)
}

unsafe extern "C" fn int_v(env: *mut c_void, object: Object, method: Method, args: Raw) -> i32 {
    if !method.is_null()
        && method == GET.load(Ordering::Acquire)
        && let Some(default) = cooled(Env::new(env), unsafe { Args::new(args) })
    {
        return default;
    }

    let original = unsafe { mem::transmute::<*mut c_void, CallIntMethodV>(ORIGINAL.load(Ordering::Acquire)) };
    unsafe { original(env, object, method, args) }
}

fn cooled(env: Env, mut args: Args) -> Option<i32> {
    let (key, default) = unsafe { (args.object(), args.int()) };
    env.read_string(key)?.starts_with(COOLDOWN).then_some(default)
}
