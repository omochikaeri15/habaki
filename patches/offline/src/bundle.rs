use std::{
    ffi::{CString, c_char, c_int, c_void},
    sync::OnceLock,
};

use proxy::log;

use super::jni::{Env, Method, Object, Shared};

const FOLDER: &str = "habaki/download/";
const MODS: &str = "habaki/";
const MODE_STREAMING: c_int = 2;
const SEEK_SET: c_int = 0;

#[link(name = "android")]
unsafe extern "C" {
    fn AAssetManager_fromJava(env: *mut c_void, manager: Object) -> *mut c_void;
    fn AAssetManager_open(manager: *mut c_void, name: *const c_char, mode: c_int) -> *mut c_void;
    fn AAsset_getLength64(asset: *mut c_void) -> i64;
    fn AAsset_seek64(asset: *mut c_void, offset: i64, whence: c_int) -> i64;
    fn AAsset_read(asset: *mut c_void, buffer: *mut c_void, count: usize) -> c_int;
    fn AAsset_close(asset: *mut c_void);
}

static MANAGER: OnceLock<Shared> = OnceLock::new();

pub(crate) fn attach(env: Env, activity: Object, get_assets: Method) {
    if MANAGER.get().is_some() {
        return;
    }

    let Some(assets) = env.call_object(activity, get_assets, &[]) else {
        log::error("offline: the activity's AssetManager could not be read");
        return;
    };

    let Some(assets) = env.global(assets) else {
        log::error("offline: the AssetManager could not be kept");
        return;
    };

    let manager = unsafe { AAssetManager_fromJava(env.raw(), assets.0) };

    if manager.is_null() || MANAGER.set(Shared(manager)).is_err() {
        log::warn("offline: the AssetManager was already attached or is missing");
    }
}

pub(crate) struct Asset {
    raw: *mut c_void,
    pub(crate) start: u64,
    pub(crate) length: u64,
}

unsafe impl Send for Asset {}

impl Asset {
    pub(crate) fn open(name: &str, start: u64) -> Option<Self> {
        let manager = MANAGER.get()?.0;
        let path = CString::new(format!("{FOLDER}{name}")).ok()?;
        let raw = unsafe { AAssetManager_open(manager, path.as_ptr(), MODE_STREAMING) };

        if raw.is_null() {
            return None;
        }

        let asset = Self { raw, start, length: u64::try_from(unsafe { AAsset_getLength64(raw) }).unwrap_or(0) };
        let offset = i64::try_from(start).ok()?;

        (start <= asset.length && unsafe { AAsset_seek64(raw, offset, SEEK_SET) } == offset).then_some(asset)
    }

    pub(crate) fn read(&mut self, buffer: &mut [u8]) -> usize {
        usize::try_from(unsafe { AAsset_read(self.raw, buffer.as_mut_ptr().cast(), buffer.len()) }).unwrap_or(0)
    }
}

impl Drop for Asset {
    fn drop(&mut self) {
        unsafe { AAsset_close(self.raw) };
    }
}

pub(crate) fn read(name: &str) -> Option<String> {
    let manager = MANAGER.get()?.0;
    let path = CString::new(format!("{MODS}{name}")).ok()?;
    let raw = unsafe { AAssetManager_open(manager, path.as_ptr(), MODE_STREAMING) };

    if raw.is_null() {
        return None;
    }

    let mut asset = Asset { raw, start: 0, length: 0 };
    let mut bytes = Vec::new();
    let mut chunk = [0u8; 4096];
    while let read @ 1.. = asset.read(&mut chunk) {
        bytes.extend_from_slice(&chunk[..read]);
    }

    String::from_utf8(bytes).map_err(|_| log::warn(&format!("offline: {name} is not UTF-8 text"))).ok()
}
