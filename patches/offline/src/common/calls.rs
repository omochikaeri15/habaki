use std::{
    ffi::c_void,
    mem, ptr,
    sync::atomic::{AtomicPtr, Ordering},
};

use proxy::{
    jni::{CALL_BOOLEAN_METHOD_V, CALL_INT_METHOD_V, CALL_OBJECT_METHOD_V, CALL_VOID_METHOD_V, Env, Method, Object},
    varargs::{Args, Raw},
};

use crate::domains::{account::inquiry, requests::transport, services::{admob, ads, billing, network}, views::webview};

use super::prefs;

type CallIntMethodV = unsafe extern "C" fn(*mut c_void, Object, Method, Raw) -> i32;
type CallBooleanMethodV = unsafe extern "C" fn(*mut c_void, Object, Method, Raw) -> u8;
type CallVoidMethodV = unsafe extern "C" fn(*mut c_void, Object, Method, Raw);
type CallObjectMethodV = unsafe extern "C" fn(*mut c_void, Object, Method, Raw) -> Object;

static INT: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static BOOLEAN: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static VOID: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static OBJECT: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static TARGET: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());

pub(crate) fn hook(env: Env, target: Method) -> bool {
    TARGET.store(target, Ordering::Release);

    env.swap(CALL_INT_METHOD_V, int_v as CallIntMethodV as *const c_void, &INT)
        && env.swap(CALL_BOOLEAN_METHOD_V, boolean_v as CallBooleanMethodV as *const c_void, &BOOLEAN)
        && env.swap(CALL_VOID_METHOD_V, void_v as CallVoidMethodV as *const c_void, &VOID)
        && env.swap(CALL_OBJECT_METHOD_V, object_v as CallObjectMethodV as *const c_void, &OBJECT)
}

unsafe extern "C" fn int_v(env: *mut c_void, object: Object, method: Method, args: Raw) -> i32 {
    transport::prime(Env::new(env), object);

    if !method.is_null() && method == TARGET.load(Ordering::Acquire) {
        return transport::request(Env::new(env), object, unsafe { Args::new(args) });
    }

    if let Some(value) = webview::int_call(Env::new(env), object, method, unsafe { Args::new(args) }) {
        return value;
    }

    if prefs::watched(method)
        && let Some(value) = prefs::answer(Env::new(env), unsafe { Args::new(args) })
    {
        return value;
    }

    let original = unsafe { mem::transmute::<*mut c_void, CallIntMethodV>(INT.load(Ordering::Acquire)) };
    unsafe { original(env, object, method, args) }
}

unsafe extern "C" fn boolean_v(env: *mut c_void, object: Object, method: Method, args: Raw) -> u8 {
    if let Some(value) = network::answer(method).or_else(|| billing::ready(method)).or_else(|| ads::available(method)).or_else(|| webview::bool_call(Env::new(env), object, method, unsafe { Args::new(args) })).or_else(|| prefs::answer_boolean(Env::new(env), method, unsafe { Args::new(args) })) {
        return value;
    }

    let original = unsafe { mem::transmute::<*mut c_void, CallBooleanMethodV>(BOOLEAN.load(Ordering::Acquire)) };
    unsafe { original(env, object, method, args) }
}

unsafe extern "C" fn void_v(env: *mut c_void, object: Object, method: Method, args: Raw) {
    transport::prime(Env::new(env), object);

    if billing::blocks(method) || admob::blocks(method) || ads::answer(Env::new(env), method) || webview::void_call(Env::new(env), object, method, unsafe { Args::new(args) }) {
        return;
    }

    let original = unsafe { mem::transmute::<*mut c_void, CallVoidMethodV>(VOID.load(Ordering::Acquire)) };
    unsafe { original(env, object, method, args) }
}

unsafe extern "C" fn object_v(env: *mut c_void, object: Object, method: Method, args: Raw) -> Object {
    transport::prime(Env::new(env), object);

    if let Some(value) = inquiry::localize(Env::new(env), method, unsafe { Args::new(args) }) {
        return value;
    }

    if let Some(value) = webview::object_call(Env::new(env), object, method, unsafe { Args::new(args) }) {
        return value;
    }

    let original = unsafe { mem::transmute::<*mut c_void, CallObjectMethodV>(OBJECT.load(Ordering::Acquire)) };
    unsafe { original(env, object, method, args) }
}
