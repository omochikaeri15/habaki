use std::sync::atomic::{AtomicUsize, Ordering};

use proxy::{Build, log};

use super::image;

struct Addresses {
    build: &'static str,
    state: usize,
    reference: usize,
    reference_bytes: &'static [u8],
    store: usize,
    store_bytes: &'static [u8],
    expected: usize,
}

const TABLE: &[Addresses] = &[
    Addresses {
        build: "11b681f0f4ade956a112e09769917aed4d6c2b0e",
        state: 0xc3_dd18,
        reference: 0x33_8f80,
        reference_bytes: &[0x0f, 0xb6, 0x05, 0xc1, 0x4d, 0x90, 0x00, 0x84, 0xc0, 0x74, 0x08, 0x48, 0x8d, 0x05, 0x86, 0x4d, 0x90, 0x00, 0xc3],
        store: 0x33_9e77,
        store_bytes: &[0x48, 0x98, 0x49, 0x89, 0x45, 0x20],
        expected: 0x20,
    },
    Addresses {
        build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a",
        state: 0xb6_f258,
        reference: 0x34_17ec,
        reference_bytes: &[0x60, 0x41, 0x00, 0xd0, 0x00, 0x60, 0x09, 0x91],
        store: 0x33_9128,
        store_bytes: &[0x08, 0x7c, 0x40, 0x93, 0x88, 0x12, 0x00, 0xf9],
        expected: 0x20,
    },
    Addresses {
        build: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e",
        state: 0xa6_bb40,
        reference: 0x1f_4050,
        reference_bytes: &[0x60, 0x7b, 0x87, 0x00],
        store: 0x1f_4f20,
        store_bytes: &[0x14, 0x00, 0x85, 0xe5],
        expected: 0x14,
    },
    Addresses {
        build: "5dceb1d1188b0bede090e70987aa823161a08844",
        state: 0xc5_a848,
        reference: 0x2c_2948,
        reference_bytes: &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x5b, 0x81, 0xc3, 0xdb, 0x3c, 0x99, 0x00, 0x0f, 0xb6, 0x83, 0x3c, 0x42, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x0d, 0x8d, 0x83, 0x20, 0x42, 0x00, 0x00],
        store: 0x2c_37af,
        store_bytes: &[0x89, 0x47, 0x14],
        expected: 0x14,
    },
];

static SIZE: AtomicUsize = AtomicUsize::new(0);

pub(crate) fn install(build: &Build) {
    let Some(at) = TABLE.iter().find(|at| at.build == build.id) else {
        log::error("offline: no downloader addresses for this build; payload downloads will fail their size check");
        return;
    };

    let Some(base) = image::base() else {
        log::error("offline: the game library's base could not be found; payload downloads will fail their size check");
        return;
    };

    if !image::holds(base, at.reference, at.reference_bytes) || !image::holds(base, at.store, at.store_bytes) {
        log::error("offline: the downloader code does not match; payload downloads will fail their size check");
        return;
    }

    SIZE.store(base + at.state + at.expected, Ordering::Release);
}

pub(crate) fn expect(length: u64) {
    let address = SIZE.load(Ordering::Acquire);

    if address != 0
        && let Ok(length) = isize::try_from(length)
    {
        let previous = unsafe { (address as *const isize).read_volatile() };
        unsafe { (address as *mut isize).write_volatile(length) };
        log::info(&format!("offline: download size check moved from {previous} to {length} bytes"));
    }
}
