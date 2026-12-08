use std::{
    ffi::{CStr, c_int, c_void},
    fmt::Write,
    mem,
    ptr::NonNull,
    slice,
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

use libc::{PT_LOAD, PT_NOTE, RTLD_NOLOAD, RTLD_NOW, __system_property_get, c_char, dl_iterate_phdr, dl_phdr_info, dlerror, dlopen, dlsym};

use super::{Build, Patch, jni::Vm, log, notice};

const ORIGINAL: &CStr = c"libponos-lib.so";
const ENTRY: &CStr = c"JNI_OnLoad";
const JNI_ERR: i32 = -1;
const JNI_VERSION_1_6: i32 = 0x0001_0006;
const NT_GNU_BUILD_ID: usize = 3;
const DETAILS: usize = 3;
const ABI: &CStr = c"ro.product.cpu.abi";
const PROPERTY: usize = 92;
const UNDER_TRANSLATION: &str = "this device runs the game's ARM code through a translation layer, where the game freezes while loading; on this device only its x86 code runs";

static VM: OnceLock<Vm> = OnceLock::new();
static INSTALLED: AtomicBool = AtomicBool::new(false);

pub type OnLoad = unsafe extern "C" fn(*mut c_void, *mut c_void) -> i32;

pub struct Member {
    pub patch: &'static Patch,
    pub install: fn(&Build, *mut c_void) -> bool,
}

pub enum Next {
    Forward(OnLoad),
    Return(i32),
}

struct Failure {
    names: String,
    title: Option<&'static str>,
    reason: &'static str,
    outcome: Option<&'static str>,
    details: Vec<String>,
}

enum Outcome {
    Installed,
    Skipped(Failure),
    Stopped(Failure),
}

impl Outcome {
    fn failed(required: bool, names: String, reason: &'static str, details: Vec<String>) -> Self {
        Self::of(required, Failure { names, title: None, reason, outcome: None, details })
    }

    fn translated(required: bool, names: String) -> Self {
        let (outcome, details) = if required { (notice::CANNOT_START, Vec::new()) } else { (notice::UNPATCHED, vec![names.replace(" + ", ", ")]) };

        Self::of(required, Failure { names, title: Some(notice::TRANSLATION), reason: notice::TRANSLATED, outcome: Some(outcome), details })
    }

    fn of(required: bool, failure: Failure) -> Self {
        if required { Self::Stopped(failure) } else { Self::Skipped(failure) }
    }
}

pub fn load(members: &[Member], vm: *mut c_void) -> Next {
    VM.get_or_init(|| Vm::new(vm));
    let name = members.iter().map(|member| member.patch.name).collect::<Vec<_>>().join(" + ");
    let required = members.iter().any(|member| member.patch.required);
    let handle = unsafe { dlopen(ORIGINAL.as_ptr(), RTLD_NOW | RTLD_NOLOAD) };

    if handle.is_null() {
        log::error(&format!("{name}: the game library is not loaded: {}", last_error()));
        return Next::Return(JNI_ERR);
    }

    let entry = unsafe { dlsym(handle, ENTRY.as_ptr()) };
    let forward = || if entry.is_null() { Next::Return(JNI_VERSION_1_6) } else { Next::Forward(unsafe { mem::transmute::<*mut c_void, OnLoad>(entry) }) };

    if INSTALLED.load(Ordering::Acquire) {
        log::warn(&format!("{name}: loaded again in one process; the patches are already in place"));
        return forward();
    }

    let id = (!entry.is_null()).then(|| build_id(entry as usize)).flatten();
    let build = id.as_deref().and_then(|id| shared(members, id));

    let outcome = match (build, id.as_deref()) {
        _ if translating() => {
            log::error(&format!("{name}: {UNDER_TRANSLATION}"));
            Outcome::translated(required, name)
        }
        (Some(build), _) => {
            let label = format!("build {} ({} {})", build.id, build.region.code(), build.version);
            install(members, build, vm, &name, &label)
        }
        (None, Some(id)) => {
            let found = format!("build {}", hex(id));
            let text = format!("{name}: {found} is not supported");

            if required {
                log::error(&text);
            } else {
                log::warn(&format!("{text}, the game runs without the patch"));
            }

            Outcome::failed(required, name, notice::UNSUPPORTED, vec![found])
        }
        (None, None) => {
            let missing = if entry.is_null() { "the game library has no load entry" } else { "the game library has no build ID" };
            log::error(&format!("{name}: the game library's build ID could not be read: {missing}"));
            Outcome::failed(required, name, notice::UNREADABLE, vec![missing.to_owned()])
        }
    };

    match outcome {
        Outcome::Installed => {
            INSTALLED.store(true, Ordering::Release);
            forward()
        }
        Outcome::Skipped(failure) => {
            INSTALLED.store(true, Ordering::Release);
            notice::warn(vm, failure.title.unwrap_or(&failure.names), failure.reason, failure.outcome, &failure.details);
            forward()
        }
        Outcome::Stopped(failure) => {
            log::error(&format!("{}: the patch is required, so the game stops here", failure.names));
            Next::Return(if notice::stop(vm, failure.title.unwrap_or(&failure.names), failure.reason, failure.outcome, &failure.details) { JNI_VERSION_1_6 } else { JNI_ERR })
        }
    }
}

fn translating() -> bool {
    let mut value = [0 as c_char; PROPERTY];
    let length = unsafe { __system_property_get(ABI.as_ptr(), value.as_mut_ptr()) };

    cfg!(any(target_arch = "aarch64", target_arch = "arm")) && length > 0 && unsafe { CStr::from_ptr(value.as_ptr()) }.to_bytes().starts_with(b"x86")
}

fn shared<'a>(members: &'a [Member], id: &[u8]) -> Option<&'a Build> {
    let build = members.first()?.patch.builds.iter().find(|build| build.matches(id))?;

    members.iter().all(|member| member.patch.builds.iter().any(|build| build.matches(id))).then_some(build)
}

fn install(members: &[Member], build: &Build, vm: *mut c_void, name: &str, label: &str) -> Outcome {
    let mut skipped = Vec::new();
    let mut details = Vec::new();

    for member in members {
        let (installed, mut problems) = log::capture(|| (member.install)(build, vm));

        if installed {
            continue;
        }

        let last = problems.split_off(problems.len().saturating_sub(DETAILS));

        if member.patch.required {
            log::error(&format!("{}: {label}, installing failed", member.patch.name));
            return Outcome::failed(true, member.patch.name.to_owned(), notice::FAILED, last);
        }

        log::warn(&format!("{}: {label}, installing failed, the game runs without it", member.patch.name));
        skipped.push(member.patch.name);
        details.extend(last);
    }

    if skipped.is_empty() {
        log::info(&format!("{name}: {label}, installed"));
        return Outcome::Installed;
    }

    Outcome::failed(false, skipped.join(" + "), notice::FAILED, details)
}

pub fn original(symbol: &CStr) -> Option<NonNull<c_void>> {
    let handle = unsafe { dlopen(ORIGINAL.as_ptr(), RTLD_NOW | RTLD_NOLOAD) };

    if handle.is_null() {
        return None;
    }

    NonNull::new(unsafe { dlsym(handle, symbol.as_ptr()) })
}

pub(crate) fn vm() -> Option<Vm> {
    VM.get().copied()
}

pub fn own_build_id() -> Option<Vec<u8>> {
    build_id(own_build_id as fn() -> Option<Vec<u8>> as usize)
}

fn last_error() -> String {
    let text = unsafe { dlerror() };

    if text.is_null() { String::new() } else { unsafe { CStr::from_ptr(text) }.to_string_lossy().into_owned() }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::with_capacity(bytes.len() * 2), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}

struct Search {
    addr: usize,
    id: Option<Vec<u8>>,
}

fn build_id(addr: usize) -> Option<Vec<u8>> {
    let mut search = Search { addr, id: None };
    unsafe { dl_iterate_phdr(Some(visit), (&raw mut search).cast()) };
    search.id
}

unsafe extern "C" fn visit(info: *mut dl_phdr_info, _: usize, data: *mut c_void) -> c_int {
    let (info, search) = unsafe { (&*info, &mut *data.cast::<Search>()) };
    let base = info.dlpi_addr as usize;
    let headers = unsafe { slice::from_raw_parts(info.dlpi_phdr, usize::from(info.dlpi_phnum)) };

    let inside = headers
        .iter()
        .any(|header| header.p_type == PT_LOAD && (base + header.p_vaddr as usize..base + (header.p_vaddr + header.p_memsz) as usize).contains(&search.addr));

    if !inside {
        return 0;
    }

    search.id = headers.iter().filter(|header| header.p_type == PT_NOTE).find_map(|header| {
        let notes = unsafe { slice::from_raw_parts((base + header.p_vaddr as usize) as *const u8, header.p_memsz as usize) };
        gnu_build_id(notes).map(<[u8]>::to_vec)
    });

    1
}

fn gnu_build_id(notes: &[u8]) -> Option<&[u8]> {
    let mut at = 0;

    while let Some(header) = notes.get(at..at + 12) {
        let word = |i: usize| u32::from_ne_bytes([header[i], header[i + 1], header[i + 2], header[i + 3]]) as usize;
        let (name_len, desc_len, kind) = (word(0), word(4), word(8));
        let name = at + 12;
        let desc = name + name_len.next_multiple_of(4);

        if kind == NT_GNU_BUILD_ID && notes.get(name..name + name_len) == Some(b"GNU\0".as_slice()) {
            return notes.get(desc..desc + desc_len);
        }

        at = desc + desc_len.next_multiple_of(4);
    }

    None
}
