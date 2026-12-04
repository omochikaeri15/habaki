use std::{
    ffi::{CStr, c_void},
    mem, ptr,
    sync::atomic::{AtomicPtr, Ordering},
};

use proxy::{
    Build,
    jni::{CALL_VOID_METHOD_V, Method, Object, Vm},
    log,
    varargs::Raw,
};

const ACTIVITY: &CStr = c"jp/co/ponos/battlecats/MyActivity";
const REQUEST: &CStr = c"requestNotificationPermission";
const SIGNATURE: &CStr = c"()V";

type CallVoidMethodV = unsafe extern "C" fn(*mut c_void, Object, Method, Raw);

static PROMPT: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static ORIGINAL: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());

pub(crate) fn install(_: &Build, vm: *mut c_void) -> bool {
    let Some(env) = Vm::new(vm).env() else {
        log::error("antinag: no JNI environment while loading; the notification prompt stays");
        return false;
    };

    if !env.push_frame(4) {
        log::error("antinag: no room for local references while loading; the notification prompt stays");
        return false;
    }

    let method = env.find_class(ACTIVITY).and_then(|class| env.method(class, REQUEST, SIGNATURE));
    env.pop_frame();

    let Some(method) = method else {
        log::error("antinag: the game's notification permission request could not be resolved; the prompt stays");
        return false;
    };

    PROMPT.store(method, Ordering::Release);
    env.swap(CALL_VOID_METHOD_V, void_v as CallVoidMethodV as *const c_void, &ORIGINAL)
}

unsafe extern "C" fn void_v(env: *mut c_void, object: Object, method: Method, args: Raw) {
    if !method.is_null() && method == PROMPT.load(Ordering::Acquire) {
        log::info("antinag: the notification permission prompt was skipped");
        return;
    }

    let original = unsafe { mem::transmute::<*mut c_void, CallVoidMethodV>(ORIGINAL.load(Ordering::Acquire)) };
    unsafe { original(env, object, method, args) }
}
