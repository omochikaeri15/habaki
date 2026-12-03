use std::sync::OnceLock;

use proxy::{Build, log};

use super::{
    cxx::{Returned, Text},
    image,
};

const BEGIN: usize = 8;
const END: usize = 0x10;
const LARGEST: usize = 64 << 20;
const BATTLECATS: &[u8] = b"battlecats";

type Registry = unsafe extern "C" fn() -> usize;
type Lookup = unsafe extern "C" fn(usize, *const Text, *mut u8) -> Returned;
type LookupAlt = unsafe extern "C" fn(usize, *const Text) -> Returned;
type Decrypt = unsafe extern "C" fn(*const Returned) -> Returned;
type Key = unsafe extern "C" fn(*const Text) -> Opaque;
type DecryptWith = unsafe extern "C" fn(*const Opaque, *const Returned) -> Returned;

#[repr(C)]
#[derive(Clone, Copy)]
struct Opaque([usize; 8]);

unsafe impl Send for Opaque {}
unsafe impl Sync for Opaque {}

struct Addresses {
    build: &'static str,
    registry: (usize, [u8; 16]),
    lookup: (usize, [u8; 16]),
    lookup_alt: (usize, [u8; 16]),
    cbc: (usize, [u8; 16]),
    key: (usize, [u8; 16]),
    ecb: (usize, [u8; 16]),
}

const TABLE: &[Addresses] = &[
    Addresses {
        build: "11b681f0f4ade956a112e09769917aed4d6c2b0e",
        registry: (0x36_d200, [0x0f, 0xb6, 0x05, 0x91, 0x0e, 0x8d, 0x00, 0x84, 0xc0, 0x74, 0x08, 0x48, 0x8d, 0x05, 0x16, 0x0e]),
        lookup: (0x36_db70, [0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x53, 0x48, 0x83, 0xec]),
        lookup_alt: (0x36_dd70, [0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x53, 0x48, 0x83, 0xec]),
        cbc: (0x38_abf0, [0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x53, 0x48, 0x81, 0xec]),
        key: (0x38_a6a0, [0x55, 0x48, 0x89, 0xe5, 0x41, 0x56, 0x53, 0x48, 0x83, 0xec, 0x20, 0x48, 0x89, 0xfb, 0x64, 0x48]),
        ecb: (0x38_ab00, [0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x53, 0x48, 0x83, 0xec, 0x28, 0x49, 0x89, 0xd6]),
    },
    Addresses {
        build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a",
        registry: (0x36_a5c8, [0xfd, 0x7b, 0xbf, 0xa9, 0xfd, 0x03, 0x00, 0x91, 0x28, 0x40, 0x00, 0xb0, 0x08, 0x61, 0x17, 0x91]),
        lookup: (0x36_af04, [0xff, 0x03, 0x02, 0xd1, 0xfd, 0x7b, 0x03, 0xa9, 0xf9, 0x23, 0x00, 0xf9, 0xf8, 0x5f, 0x05, 0xa9]),
        lookup_alt: (0x36_b110, [0xff, 0x03, 0x03, 0xd1, 0xfd, 0x7b, 0x07, 0xa9, 0xfa, 0x67, 0x08, 0xa9, 0xf8, 0x5f, 0x09, 0xa9]),
        cbc: (0x38_6b10, [0xff, 0x43, 0x04, 0xd1, 0xfd, 0x7b, 0x0d, 0xa9, 0xfc, 0x5f, 0x0e, 0xa9, 0xf6, 0x57, 0x0f, 0xa9]),
        key: (0x38_6564, [0xff, 0x03, 0x01, 0xd1, 0xfd, 0x7b, 0x02, 0xa9, 0xf4, 0x4f, 0x03, 0xa9, 0xfd, 0x83, 0x00, 0x91]),
        ecb: (0x38_6a10, [0xff, 0x83, 0x01, 0xd1, 0xfd, 0x7b, 0x03, 0xa9, 0xf5, 0x23, 0x00, 0xf9, 0xf4, 0x4f, 0x05, 0xa9]),
    },
];

struct Game {
    registry: Registry,
    lookup: Lookup,
    lookup_alt: LookupAlt,
    cbc: Decrypt,
    key: Key,
    ecb: DecryptWith,
}

static GAME: OnceLock<Game> = OnceLock::new();
static KEY: OnceLock<Opaque> = OnceLock::new();

pub(crate) fn install(build: &Build) {
    let Some(at) = TABLE.iter().find(|at| at.build == build.id) else {
        log::warn("offline: no file layer addresses for this build; generated pages have no unit data");
        return;
    };

    let Some(base) = image::base() else {
        log::warn("offline: the game library's base could not be found; generated pages have no unit data");
        return;
    };

    let all = [at.registry, at.lookup, at.lookup_alt, at.cbc, at.key, at.ecb].iter().all(|(offset, head)| image::holds(base, *offset, head));
    if !all {
        log::warn("offline: the game's file layer does not match; generated pages have no unit data");
        return;
    }

    let game = Game {
        registry: unsafe { std::mem::transmute::<usize, Registry>(base + at.registry.0) },
        lookup: unsafe { std::mem::transmute::<usize, Lookup>(base + at.lookup.0) },
        lookup_alt: unsafe { std::mem::transmute::<usize, LookupAlt>(base + at.lookup_alt.0) },
        cbc: unsafe { std::mem::transmute::<usize, Decrypt>(base + at.cbc.0) },
        key: unsafe { std::mem::transmute::<usize, Key>(base + at.key.0) },
        ecb: unsafe { std::mem::transmute::<usize, DecryptWith>(base + at.ecb.0) },
    };

    if GAME.set(game).is_err() {
        log::warn("offline: the file layer was installed twice");
    }
}

fn bytes_of(data: Returned) -> Option<Vec<u8>> {
    if data.object == 0 {
        return None;
    }
    let (begin, end) = unsafe { (((data.object + BEGIN) as *const usize).read(), ((data.object + END) as *const usize).read()) };
    if begin == 0 || end < begin || end - begin > LARGEST {
        return None;
    }
    Some(unsafe { std::slice::from_raw_parts(begin as *const u8, end - begin) }.to_vec())
}

pub(crate) fn read(name: &str) -> Option<Vec<u8>> {
    let game = GAME.get()?;
    let text = Text::long(name.as_bytes());
    let registry = unsafe { (game.registry)() };
    if registry == 0 {
        return None;
    }

    let mut plain = 0u8;
    let raw = unsafe { (game.lookup)(registry, &raw const text, &raw mut plain) };
    let decrypted = if raw.object != 0 {
        if plain != 0 { None } else { Some(unsafe { (game.cbc)(&raw const raw) }) }
    } else {
        raw.release();
        let raw = unsafe { (game.lookup_alt)(registry, &raw const text) };
        if raw.object == 0 {
            raw.release();
            return None;
        }
        let key = KEY.get_or_init(|| {
            let name = Text::long(BATTLECATS);
            unsafe { (game.key)(&raw const name) }
        });
        let decrypted = unsafe { (game.ecb)(key, &raw const raw) };
        raw.release();
        return finish(decrypted);
    };

    match decrypted {
        Some(decrypted) => {
            raw.release();
            finish(decrypted)
        }
        None => finish(raw),
    }
}

fn finish(data: Returned) -> Option<Vec<u8>> {
    let bytes = bytes_of(data);
    data.release();
    bytes
}
