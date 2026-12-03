use std::{
    ffi::c_void,
    fs, mem, ptr,
    sync::atomic::{AtomicPtr, Ordering},
};

use libc::{_SC_PAGESIZE, PROT_EXEC, PROT_READ, PROT_WRITE, mprotect, sysconf};
use proxy::log;

use super::{
    inquiry,
    ads,
    jni::{CALL_BOOLEAN_METHOD_V, CALL_INT_METHOD_V, CALL_OBJECT_METHOD_V, CALL_VOID_METHOD_V, Env, Method, Object},
    prefs, transport,
    varargs::{Args, Raw},
    webview,
};

type CallIntMethodV = unsafe extern "C" fn(*mut c_void, Object, Method, Raw) -> i32;
type CallBooleanMethodV = unsafe extern "C" fn(*mut c_void, Object, Method, Raw) -> u8;
type CallVoidMethodV = unsafe extern "C" fn(*mut c_void, Object, Method, Raw);
type CallObjectMethodV = unsafe extern "C" fn(*mut c_void, Object, Method, Raw) -> Object;

static INT: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static BOOLEAN: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static VOID: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static OBJECT: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static TARGET: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());

pub(super) fn hook(env: Env, target: Method) -> bool {
    TARGET.store(target, Ordering::Release);

    swap(env, CALL_INT_METHOD_V, int_v as CallIntMethodV as *const c_void, &INT)
        && swap(env, CALL_BOOLEAN_METHOD_V, boolean_v as CallBooleanMethodV as *const c_void, &BOOLEAN)
        && swap(env, CALL_VOID_METHOD_V, void_v as CallVoidMethodV as *const c_void, &VOID)
        && swap(env, CALL_OBJECT_METHOD_V, object_v as CallObjectMethodV as *const c_void, &OBJECT)
}

fn swap(env: Env, index: usize, ours: *const c_void, original: &AtomicPtr<c_void>) -> bool {
    let slot = unsafe { env.table().add(index) }.cast_mut();
    let current = unsafe { slot.read() };

    if current == ours {
        return true;
    }

    original.store(current.cast_mut(), Ordering::Release);
    write(slot, ours)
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
    if let Some(value) = ads::available(method).or_else(|| webview::bool_call(Env::new(env), object, method, unsafe { Args::new(args) })).or_else(|| prefs::answer_boolean(Env::new(env), method, unsafe { Args::new(args) })) {
        return value;
    }

    let original = unsafe { mem::transmute::<*mut c_void, CallBooleanMethodV>(BOOLEAN.load(Ordering::Acquire)) };
    unsafe { original(env, object, method, args) }
}

unsafe extern "C" fn void_v(env: *mut c_void, object: Object, method: Method, args: Raw) {
    transport::prime(Env::new(env), object);

    if ads::answer(Env::new(env), method) || webview::void_call(Env::new(env), object, method, unsafe { Args::new(args) }) {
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

pub(super) fn write(slot: *mut *const c_void, value: *const c_void) -> bool {
    let Ok(page) = usize::try_from(unsafe { sysconf(_SC_PAGESIZE) }) else {
        log::error("offline: the page size could not be read");
        return false;
    };
    let start = (slot as usize & !(page - 1)) as *mut c_void;

    let Some(protection) = protection(slot as usize) else {
        log::error("offline: the JNI function table is not in any mapping");
        return false;
    };

    if unsafe { mprotect(start, page, PROT_READ | PROT_WRITE) } != 0 {
        log::error("offline: the JNI function table could not be made writable");
        return false;
    }

    unsafe { slot.write_volatile(value) };

    if unsafe { mprotect(start, page, protection) } != 0 {
        log::warn("offline: the JNI function table's protection could not be restored");
    }

    true
}

fn protection(addr: usize) -> Option<i32> {
    let maps = fs::read_to_string("/proc/self/maps").ok()?;

    maps.lines().find_map(|line| {
        let mut fields = line.split_whitespace();
        let (start, end) = fields.next()?.split_once('-')?;
        let range = usize::from_str_radix(start, 16).ok()?..usize::from_str_radix(end, 16).ok()?;
        let flags = fields.next()?.as_bytes();

        range.contains(&addr).then(|| {
            [(b'r', PROT_READ), (b'w', PROT_WRITE), (b'x', PROT_EXEC)]
                .iter()
                .zip(flags)
                .filter(|&(&(wanted, _), &flag)| wanted == flag)
                .fold(0, |all, (&(_, bit), _)| all | bit)
        })
    })
}
