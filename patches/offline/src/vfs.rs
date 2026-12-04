use std::{
    collections::HashMap,
    ffi::{CStr, c_char, c_int, c_void},
    ptr,
    sync::{LazyLock, Mutex, OnceLock},
};

use libc::{FILE, SEEK_CUR, SEEK_END, SEEK_SET, pread64, stat as Stat};
use proxy::{image, imports, log};

use super::{bundle, payload};

const FOLDER: &str = "habaki/download";
const STORE: &str = "habaki/download/store";
const RECIPE: &str = ".recipe";
const FIRST_FAKE: c_int = 0x7000_0000;
const MODE: u32 = 0o100_444;

type Read = unsafe extern "C" fn(*mut c_void, *mut c_char, c_int) -> c_int;
type Write = unsafe extern "C" fn(*mut c_void, *const c_char, c_int) -> c_int;
type Seek = unsafe extern "C" fn(*mut c_void, i64, c_int) -> i64;
type Close = unsafe extern "C" fn(*mut c_void) -> c_int;

unsafe extern "C" {
    fn funopen64(cookie: *const c_void, read: Option<Read>, write: Option<Write>, seek: Option<Seek>, close: Option<Close>) -> *mut FILE;
}

#[link(name = "android")]
unsafe extern "C" {
    fn AAssetManager_fromJava(env: *mut c_void, manager: *mut c_void) -> *mut c_void;
}

struct Entry {
    size: u64,
    pieces: Vec<(u64, u64, u64)>,
}

struct Index {
    files: HashMap<String, Entry>,
    fd: c_int,
    start: u64,
}

struct Cookie {
    entry: &'static Entry,
    position: u64,
    fd: c_int,
    file: *mut FILE,
    name: String,
    reads: u64,
    bytes: u64,
    short: u64,
    farthest: u64,
    beyond: u64,
}

struct Open {
    next: c_int,
    by_file: HashMap<usize, c_int>,
    by_fd: HashMap<c_int, u64>,
}

static INDEX: OnceLock<Index> = OnceLock::new();
static OPEN: LazyLock<Mutex<Open>> = LazyLock::new(|| Mutex::new(Open { next: FIRST_FAKE, by_file: HashMap::new(), by_fd: HashMap::new() }));

pub(crate) fn install() {
    let Some(base) = image::base() else {
        log::error("offline: the game library's base could not be found; payload files will be extracted as usual");
        return;
    };

    let hooks: [(&str, *const c_void); 7] = [
        ("AAssetManager_fromJava", from_java_hook as unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void as *const c_void),
        ("fopen", fopen_hook as unsafe extern "C" fn(*const c_char, *const c_char) -> *mut FILE as *const c_void),
        ("freopen", freopen_hook as unsafe extern "C" fn(*const c_char, *const c_char, *mut FILE) -> *mut FILE as *const c_void),
        ("stat", stat_hook as unsafe extern "C" fn(*const c_char, *mut Stat) -> c_int as *const c_void),
        ("fileno", fileno_hook as unsafe extern "C" fn(*mut FILE) -> c_int as *const c_void),
        ("fstat", fstat_hook as unsafe extern "C" fn(c_int, *mut Stat) -> c_int as *const c_void),
        ("fsync", fsync_hook as unsafe extern "C" fn(c_int) -> c_int as *const c_void),
    ];

    for (name, hook) in hooks {
        let patched = imports::redirect(base, name, hook as usize);
        if patched == 0 {
            log::error(&format!("offline: the game's import of {name} was not found; payload files may be extracted as usual"));
        }
    }
}

pub(crate) fn index() {
    if INDEX.get().is_some() {
        return;
    }

    let mut names: Vec<String> = bundle::names(FOLDER).into_iter().filter(|name| name.ends_with(RECIPE)).collect();
    names.sort_unstable();

    let mut files: HashMap<String, Entry> = HashMap::new();
    let mut recipes = 0;
    for name in &names {
        let Some(text) = bundle::text(&format!("{FOLDER}/{name}")) else {
            continue;
        };
        let Some(entries) = payload::entries(&text) else {
            log::warn(&format!("offline: recipe {name} could not be read; its files will be downloaded"));
            continue;
        };
        recipes += 1;
        for entry in entries {
            let mut at = 0;
            let pieces = entry
                .pieces
                .iter()
                .filter(|(_, length)| *length > 0)
                .map(|&(offset, length)| {
                    let piece = (at, offset, length);
                    at += length;
                    piece
                })
                .collect();
            files.insert(entry.name.to_string(), Entry { size: entry.size, pieces });
        }
    }

    let Some((fd, start, _)) = bundle::descriptor(STORE) else {
        log::error("offline: the payload store has no file descriptor; payload files will be downloaded");
        return;
    };

    log::info(&format!("offline: {} files from {recipes} recipes are served from the bundled store", files.len()));
    if INDEX.set(Index { files, fd, start }).is_err() {
        log::warn("offline: the payload index was built twice");
        return;
    }

    verify();
}

fn verify() {
    let Some(index) = INDEX.get() else {
        return;
    };
    let Some((name, entry)) = index.files.iter().filter(|(name, entry)| name.ends_with(".list") && entry.size > 64).min_by_key(|(name, _)| name.len()) else {
        return;
    };

    let mut expected = vec![0u8; entry.size as usize];
    let mut at = 0usize;
    for &(_, offset, length) in &entry.pieces {
        let got = unsafe { pread64(index.fd, expected.as_mut_ptr().add(at).cast(), length as usize, (index.start + offset) as i64) };
        at += got.max(0) as usize;
    }

    let file = serve(name, entry);
    if file.is_null() {
        log::error("offline: self-check: the store-served file could not be opened");
        return;
    }

    let mut whole = vec![0u8; entry.size as usize];
    let read = unsafe { libc::fread(whole.as_mut_ptr().cast(), 1, whole.len(), file) };
    let eof = unsafe { libc::feof(file) } != 0;
    let middle = (entry.size / 2) as i64;
    let seek = unsafe { libc::fseek(file, middle as libc::c_long, SEEK_SET) };
    let tell = unsafe { libc::ftell(file) };
    let mut tail = [0u8; 16];
    let tail_read = unsafe { libc::fread(tail.as_mut_ptr().cast(), 1, tail.len(), file) };
    let fd = unsafe { libc::fileno(file) };
    let mut stat: Stat = unsafe { std::mem::zeroed() };
    let fstat = unsafe { libc::fstat(fd, &raw mut stat) };
    unsafe { libc::fclose(file) };

    let mut asset = [0u8; 64];
    let peeked = entry.pieces.first().map_or(0, |&(_, offset, _)| bundle::peek(STORE, offset, &mut asset));
    let asset_same = peeked == 64 && expected.len() >= 64 && asset[..] == expected[..64];
    let same = at == whole.len() && whole == expected;
    let tail_same = tail_read == 16 && tail[..] == expected[middle as usize..middle as usize + 16];
    log::info(&format!(
        "offline: self-check on {name}: {read} of {} bytes read, whole {}, asset view {}, eof {eof}, seek {seek}, tell {tell}, tail {}, fileno {fd:#x}, fstat {fstat} size {}",
        entry.size,
        if same { "matches" } else { "DIFFERS" },
        if asset_same { "matches" } else { "DIFFERS" },
        if tail_same { "matches" } else { "DIFFERS" },
        stat.st_size
    ));
}

fn lookup(path: *const c_char) -> Option<&'static Entry> {
    if path.is_null() {
        return None;
    }

    let index = INDEX.get()?;
    let path = unsafe { CStr::from_ptr(path) }.to_str().ok()?;
    if !path.starts_with('/') {
        return None;
    }
    index.files.get(path.rsplit('/').next()?)
}

fn path_is_absolute(path: *const c_char) -> bool {
    !path.is_null() && unsafe { path.read() } == b'/' as c_char
}

fn fill(buffer: *mut Stat, size: u64) {
    unsafe { ptr::write_bytes(buffer, 0, 1) };
    let stat = unsafe { &mut *buffer };
    stat.st_mode = MODE;
    stat.st_nlink = 1;
    stat.st_size = size as i64;
    stat.st_blksize = 4096;
    stat.st_blocks = size.div_ceil(512) as _;
}

fn fake_fd(file: *mut FILE) -> Option<c_int> {
    OPEN.lock().ok()?.by_file.get(&(file as usize)).copied()
}

fn fake_size(fd: c_int) -> Option<u64> {
    OPEN.lock().ok()?.by_fd.get(&fd).copied()
}

unsafe extern "C" fn from_java_hook(env: *mut c_void, manager: *mut c_void) -> *mut c_void {
    let native = unsafe { AAssetManager_fromJava(env, manager) };

    if bundle::adopt(native) {
        log::info("offline: the game's AssetManager was adopted at its first use");
        index();
    }

    native
}

fn serve(name: &str, entry: &'static Entry) -> *mut FILE {
    let Ok(mut open) = OPEN.lock() else {
        return ptr::null_mut();
    };

    let fd = open.next;
    let cookie = Box::into_raw(Box::new(Cookie { entry, position: 0, fd, file: ptr::null_mut(), name: name.to_string(), reads: 0, bytes: 0, short: 0, farthest: 0, beyond: 0 }));
    let file = unsafe { funopen64(cookie.cast(), Some(read as Read), None, Some(seek as Seek), Some(close as Close)) };

    if file.is_null() {
        drop(unsafe { Box::from_raw(cookie) });
        log::error("offline: a payload file could not be opened from the store");
        return ptr::null_mut();
    }

    unsafe { (*cookie).file = file };
    open.next += 1;
    open.by_file.insert(file as usize, fd);
    open.by_fd.insert(fd, entry.size);
    log::info(&format!("offline: {name} ({} bytes) is read from the bundled store", entry.size));
    file
}

unsafe extern "C" fn read(cookie: *mut c_void, buffer: *mut c_char, count: c_int) -> c_int {
    let cookie = unsafe { &mut *cookie.cast::<Cookie>() };
    let Some(index) = INDEX.get() else {
        return -1;
    };
    let count = usize::try_from(count).unwrap_or(0);
    cookie.reads += 1;
    if cookie.position >= cookie.entry.size {
        cookie.beyond += 1;
    }

    let mut done = 0usize;
    while done < count && cookie.position < cookie.entry.size {
        let at = cookie.entry.pieces.partition_point(|(start, _, _)| *start <= cookie.position).saturating_sub(1);
        let Some(&(start, offset, length)) = cookie.entry.pieces.get(at) else {
            break;
        };
        let within = cookie.position - start;
        if within >= length {
            break;
        }
        let wanted = usize::try_from(length - within).map_or(count - done, |left| left.min(count - done));
        let got = unsafe { pread64(index.fd, buffer.add(done).cast(), wanted, (index.start + offset + within) as i64) };
        if got <= 0 {
            log::error(&format!("offline: the store could not be read at piece offset {offset} + {within} ({wanted} bytes)"));
            if done == 0 {
                return -1;
            }
            break;
        }
        done += got as usize;
        cookie.position += got as u64;
    }

    cookie.bytes += done as u64;
    cookie.farthest = cookie.farthest.max(cookie.position);
    if done < count && cookie.position < cookie.entry.size {
        cookie.short += 1;
    }

    c_int::try_from(done).unwrap_or(c_int::MAX)
}

unsafe extern "C" fn seek(cookie: *mut c_void, offset: i64, whence: c_int) -> i64 {
    let cookie = unsafe { &mut *cookie.cast::<Cookie>() };
    let base = match whence {
        SEEK_SET => 0,
        SEEK_CUR => cookie.position as i64,
        SEEK_END => cookie.entry.size as i64,
        _ => return -1,
    };
    let Some(target) = base.checked_add(offset).filter(|target| *target >= 0) else {
        return -1;
    };

    cookie.position = target as u64;
    target
}

unsafe extern "C" fn close(cookie: *mut c_void) -> c_int {
    let cookie = unsafe { Box::from_raw(cookie.cast::<Cookie>()) };
    if let Ok(mut open) = OPEN.lock() {
        open.by_file.remove(&(cookie.file as usize));
        open.by_fd.remove(&cookie.fd);
    }
    log::info(&format!(
        "offline: closed {}: {} reads, {} bytes, farthest {} of {}, {} short, {} past the end",
        cookie.name, cookie.reads, cookie.bytes, cookie.farthest, cookie.entry.size, cookie.short, cookie.beyond
    ));
    0
}

unsafe extern "C" fn fopen_hook(path: *const c_char, mode: *const c_char) -> *mut FILE {
    let real = unsafe { libc::fopen(path, mode) };
    if !real.is_null() || mode.is_null() {
        return real;
    }
    if unsafe { mode.read() } != b'r' as c_char {
        if lookup(path).is_some() {
            log::warn(&format!("offline: a store-served name was opened for writing with mode {}", unsafe { CStr::from_ptr(mode) }.to_string_lossy()));
        }
        return real;
    }

    let name = unsafe { CStr::from_ptr(path) }.to_string_lossy();
    let name = name.rsplit('/').next().unwrap_or_default();

    match lookup(path) {
        Some(entry) => serve(name, entry),
        None => {
            if INDEX.get().is_some() && path_is_absolute(path) && [".list", ".pack", ".ogg", ".caf"].iter().any(|ending| name.ends_with(ending)) {
                log::warn(&format!("offline: {name} is neither on disk nor in the bundled store"));
            }
            ptr::null_mut()
        }
    }
}

unsafe extern "C" fn freopen_hook(path: *const c_char, mode: *const c_char, stream: *mut FILE) -> *mut FILE {
    if fake_fd(stream).is_some() {
        return ptr::null_mut();
    }

    unsafe { libc::freopen(path, mode, stream) }
}

unsafe extern "C" fn stat_hook(path: *const c_char, buffer: *mut Stat) -> c_int {
    let real = unsafe { libc::stat(path, buffer) };
    if real == 0 || buffer.is_null() {
        return real;
    }

    match lookup(path) {
        Some(entry) => {
            fill(buffer, entry.size);
            0
        }
        None => real,
    }
}

unsafe extern "C" fn fileno_hook(stream: *mut FILE) -> c_int {
    match fake_fd(stream) {
        Some(fd) => {
            log::warn(&format!("offline: the game asked for the descriptor of a store-served file (fake {fd:#x}); whatever reads it directly will fail"));
            fd
        }
        None => unsafe { libc::fileno(stream) },
    }
}

unsafe extern "C" fn fstat_hook(fd: c_int, buffer: *mut Stat) -> c_int {
    match fake_size(fd) {
        Some(size) if !buffer.is_null() => {
            fill(buffer, size);
            0
        }
        _ => unsafe { libc::fstat(fd, buffer) },
    }
}

unsafe extern "C" fn fsync_hook(fd: c_int) -> c_int {
    if fake_size(fd).is_some() {
        return 0;
    }

    unsafe { libc::fsync(fd) }
}
