use std::{
    ffi::{CStr, CString, c_char, c_int, c_void},
    sync::OnceLock,
};

use proxy::log;

use super::{
    jni::{Env, Method, Object, Shared},
    payload::{Source, Zip},
};

const FOLDER: &str = "habaki/download/";
const MODS: &str = "habaki/";
const STORE: &str = "store";
const RECIPE: &str = ".recipe";
const MODE_RANDOM: c_int = 1;
const MODE_STREAMING: c_int = 2;
const SEEK_SET: c_int = 0;

#[link(name = "android")]
unsafe extern "C" {
    fn AAssetManager_fromJava(env: *mut c_void, manager: Object) -> *mut c_void;
    fn AAssetManager_open(manager: *mut c_void, name: *const c_char, mode: c_int) -> *mut c_void;
    fn AAssetManager_openDir(manager: *mut c_void, name: *const c_char) -> *mut c_void;
    fn AAssetDir_getNextFileName(dir: *mut c_void) -> *const c_char;
    fn AAssetDir_close(dir: *mut c_void);
    fn AAsset_seek64(asset: *mut c_void, offset: i64, whence: c_int) -> i64;
    fn AAsset_read(asset: *mut c_void, buffer: *mut c_void, count: usize) -> c_int;
    fn AAsset_openFileDescriptor64(asset: *mut c_void, start: *mut i64, length: *mut i64) -> c_int;
    fn AAsset_close(asset: *mut c_void);
}

static MANAGER: OnceLock<Shared> = OnceLock::new();

pub(crate) fn attached() -> bool {
    MANAGER.get().is_some()
}

pub(crate) fn adopt(manager: *mut c_void) -> bool {
    !manager.is_null() && MANAGER.set(Shared(manager)).is_ok()
}

pub(crate) fn attach(env: Env, activity: Object, get_assets: Method) {
    if attached() {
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

pub(crate) enum Unavailable {
    Refused,
    Broken,
}

struct Store {
    raw: *mut c_void,
    position: u64,
}

impl Source for Store {
    fn read_at(&mut self, offset: u64, buffer: &mut [u8]) -> usize {
        if self.position != offset {
            let Ok(target) = i64::try_from(offset) else {
                return 0;
            };
            if unsafe { AAsset_seek64(self.raw, target, SEEK_SET) } != target {
                return 0;
            }
            self.position = offset;
        }

        let read = usize::try_from(unsafe { AAsset_read(self.raw, buffer.as_mut_ptr().cast(), buffer.len()) }).unwrap_or(0);
        self.position += read as u64;
        read
    }
}

impl Drop for Store {
    fn drop(&mut self) {
        unsafe { AAsset_close(self.raw) };
    }
}

pub(crate) struct Payload {
    zip: Zip,
    store: Store,
    cursor: u64,
    pub(crate) start: u64,
    pub(crate) length: u64,
}

impl Payload {
    pub(crate) fn open(name: &str, start: u64) -> Result<Self, Unavailable> {
        let recipe = text(&format!("{FOLDER}{name}{RECIPE}")).ok_or(Unavailable::Refused)?;

        let zip = Zip::new(&recipe).ok_or_else(|| {
            log::error(&format!("offline: the recipe for {name} is not a format 1 recipe the patch can build"));
            Unavailable::Broken
        })?;

        if start > zip.length {
            log::error(&format!("offline: {name} was asked from byte {start}, past its end at {}", zip.length));
            return Err(Unavailable::Broken);
        }

        let raw = open(&format!("{FOLDER}{STORE}"), MODE_RANDOM).ok_or_else(|| {
            log::error("offline: the bundled payload store is missing");
            Unavailable::Broken
        })?;

        let length = zip.length;
        Ok(Self { zip, store: Store { raw, position: 0 }, cursor: start, start, length })
    }

    pub(crate) fn read(&mut self, buffer: &mut [u8]) -> usize {
        let read = self.zip.read(&mut self.store, self.cursor, buffer);
        self.cursor += read as u64;
        read
    }
}

fn open(path: &str, mode: c_int) -> Option<*mut c_void> {
    let manager = MANAGER.get()?.0;
    let path = CString::new(path).ok()?;
    let raw = unsafe { AAssetManager_open(manager, path.as_ptr(), mode) };
    (!raw.is_null()).then_some(raw)
}

pub(crate) fn names(folder: &str) -> Vec<String> {
    let Some(manager) = MANAGER.get() else {
        return Vec::new();
    };
    let Ok(folder) = CString::new(folder) else {
        return Vec::new();
    };

    let dir = unsafe { AAssetManager_openDir(manager.0, folder.as_ptr()) };
    if dir.is_null() {
        return Vec::new();
    }

    let mut names = Vec::new();
    loop {
        let name = unsafe { AAssetDir_getNextFileName(dir) };
        if name.is_null() {
            break;
        }
        names.push(unsafe { CStr::from_ptr(name) }.to_string_lossy().into_owned());
    }
    unsafe { AAssetDir_close(dir) };

    names
}

pub(crate) fn descriptor(path: &str) -> Option<(c_int, u64, u64)> {
    let raw = open(path, MODE_RANDOM)?;
    let (mut start, mut length) = (0i64, 0i64);
    let fd = unsafe { AAsset_openFileDescriptor64(raw, &raw mut start, &raw mut length) };
    unsafe { AAsset_close(raw) };

    (fd >= 0).then(|| (fd, start.max(0) as u64, length.max(0) as u64))
}

pub(crate) fn peek(path: &str, offset: u64, buffer: &mut [u8]) -> usize {
    let Some(raw) = open(path, MODE_RANDOM) else {
        return 0;
    };
    let mut store = Store { raw, position: 0 };
    store.read_at(offset, buffer)
}

pub(crate) fn text(path: &str) -> Option<String> {
    let raw = open(path, MODE_STREAMING)?;
    let mut bytes = Vec::new();
    let mut chunk = [0u8; 4096];

    while let read @ 1.. = usize::try_from(unsafe { AAsset_read(raw, chunk.as_mut_ptr().cast(), chunk.len()) }).unwrap_or(0) {
        bytes.extend_from_slice(&chunk[..read]);
    }
    unsafe { AAsset_close(raw) };

    String::from_utf8(bytes).map_err(|_| log::warn(&format!("offline: {path} is not UTF-8 text"))).ok()
}

pub(crate) fn read(name: &str) -> Option<String> {
    text(&format!("{MODS}{name}"))
}
