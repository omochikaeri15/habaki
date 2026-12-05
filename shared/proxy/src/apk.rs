use std::{
    ffi::{CStr, CString, c_char, c_int, c_void},
    sync::OnceLock,
};

use super::{
    android,
    jni::{Env, Object, Shared},
    log,
};

const GET_ASSETS: &CStr = c"getAssets";
const GET_ASSETS_SIGNATURE: &CStr = c"()Landroid/content/res/AssetManager;";
const ACTIVITY_THREAD: &CStr = c"android/app/ActivityThread";
const CURRENT_APPLICATION: &CStr = c"currentApplication";
const CURRENT_APPLICATION_SIGNATURE: &CStr = c"()Landroid/app/Application;";
const LOCALS: i32 = 8;
const SEEK_SET: c_int = 0;

#[link(name = "android")]
unsafe extern "C" {
    fn AAssetManager_fromJava(env: *mut c_void, manager: Object) -> *mut c_void;
    fn AAssetManager_open(manager: *mut c_void, name: *const c_char, mode: c_int) -> *mut c_void;
    fn AAsset_getLength64(asset: *mut c_void) -> i64;
    fn AAsset_seek64(asset: *mut c_void, offset: i64, whence: c_int) -> i64;
    fn AAsset_read(asset: *mut c_void, buffer: *mut c_void, count: usize) -> c_int;
    fn AAsset_openFileDescriptor64(asset: *mut c_void, start: *mut i64, length: *mut i64) -> c_int;
    fn AAsset_close(asset: *mut c_void);
}

#[derive(Clone, Copy)]
pub enum Mode {
    Random = 1,
    Streaming = 2,
}

static MANAGER: OnceLock<Shared> = OnceLock::new();

pub fn attach(env: Env, activity: Object) {
    if MANAGER.get().is_some() {
        return;
    }

    let Some(java) = assets_of(env, activity) else {
        log::error("the activity's AssetManager could not be read");
        return;
    };

    keep(env, java);
    env.delete_local(java);
}

pub fn adopt(env: Env, java: Object, native: *mut c_void) -> bool {
    if native.is_null() || MANAGER.get().is_some() {
        return false;
    }

    let Some(global) = env.global(java) else {
        log::error("the game's AssetManager could not be kept");
        return false;
    };

    hold(env, global, native)
}

pub fn ready() -> bool {
    manager().is_some()
}

fn manager() -> Option<*mut c_void> {
    MANAGER
        .get()
        .or_else(|| {
            lazily();
            MANAGER.get()
        })
        .map(|shared| shared.0)
}

fn lazily() {
    let Some(vm) = android::vm() else {
        return;
    };

    if let Some(env) = vm.env() {
        from_application(env);
    } else if let Some(env) = vm.attach() {
        from_application(env);
        vm.detach();
    } else {
        log::error("this thread could not reach Java, so the AssetManager could not be attached");
    }
}

fn from_application(env: Env) {
    if !env.push_frame(LOCALS) {
        log::error("the application's AssetManager could not be read: no room for local references");
        return;
    }

    let attached = application(env).and_then(|application| assets_of(env, application)).map(|java| keep(env, java));
    env.pop_frame();

    match attached {
        Some(true) => log::info("the AssetManager was attached from the application"),
        Some(false) => {}
        None => log::error(&format!("the application's AssetManager could not be read ({})", env.failure().unwrap_or_else(|| String::from("no application yet")))),
    }
}

fn application(env: Env) -> Option<Object> {
    let class = env.find_class(ACTIVITY_THREAD)?;
    let method = env.static_method(class, CURRENT_APPLICATION, CURRENT_APPLICATION_SIGNATURE)?;
    env.call_static_object(class, method, &[])
}

fn assets_of(env: Env, context: Object) -> Option<Object> {
    if context.is_null() {
        return None;
    }

    let class = env.class_of(context)?;
    let method = env.method(class, GET_ASSETS, GET_ASSETS_SIGNATURE);
    env.delete_local(class);
    env.call_object(context, method?, &[])
}

fn keep(env: Env, java: Object) -> bool {
    let Some(global) = env.global(java) else {
        log::error("the AssetManager could not be kept");
        return false;
    };

    let native = unsafe { AAssetManager_fromJava(env.raw(), global.0) };
    if native.is_null() {
        log::error("the AssetManager has no native side");
    }

    hold(env, global, native)
}

fn hold(env: Env, global: Shared, native: *mut c_void) -> bool {
    let held = !native.is_null() && MANAGER.set(Shared(native)).is_ok();

    if !held {
        env.delete_global(global.0);
    }

    held
}

pub struct Asset {
    raw: *mut c_void,
    position: u64,
}

impl Asset {
    pub fn open(name: &str, mode: Mode) -> Option<Self> {
        let manager = manager()?;
        let name = CString::new(name).ok()?;
        let raw = unsafe { AAssetManager_open(manager, name.as_ptr(), mode as c_int) };

        (!raw.is_null()).then_some(Self { raw, position: 0 })
    }

    pub(crate) fn length(&self) -> u64 {
        u64::try_from(unsafe { AAsset_getLength64(self.raw) }).unwrap_or(0)
    }

    pub fn read_at(&mut self, offset: u64, buffer: &mut [u8]) -> usize {
        if self.position != offset {
            let Ok(target) = i64::try_from(offset) else {
                return 0;
            };
            if unsafe { AAsset_seek64(self.raw, target, SEEK_SET) } != target {
                return 0;
            }
            self.position = offset;
        }

        self.read(buffer)
    }

    pub fn whole(mut self) -> Option<Vec<u8>> {
        let length = usize::try_from(self.length()).ok()?;
        let mut bytes = vec![0u8; length];
        let mut filled = 0;

        while filled < length
            && let read @ 1.. = self.read(&mut bytes[filled..])
        {
            filled += read;
        }

        (filled == length).then_some(bytes)
    }

    pub fn descriptor(&self) -> Option<(c_int, u64)> {
        let (mut start, mut length) = (0i64, 0i64);
        let fd = unsafe { AAsset_openFileDescriptor64(self.raw, &raw mut start, &raw mut length) };

        (fd >= 0).then(|| (fd, start.max(0) as u64))
    }

    fn read(&mut self, buffer: &mut [u8]) -> usize {
        let count = buffer.len().min(c_int::MAX as usize);
        let read = usize::try_from(unsafe { AAsset_read(self.raw, buffer.as_mut_ptr().cast(), count) }).unwrap_or(0);
        self.position += read as u64;
        read
    }
}

impl Drop for Asset {
    fn drop(&mut self) {
        unsafe { AAsset_close(self.raw) };
    }
}
