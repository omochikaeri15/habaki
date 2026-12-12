use std::ffi::c_void;

use proxy::{Build, image, log};

struct Target {
    build: &'static str,
    offset: usize,
    expected: &'static [u8],
    replacement: &'static [u8],
}

const NOP_X86: &[u8] = &[0x66, 0x0f, 0x1f, 0x44, 0x00, 0x00];
const NOP_ARM64: &[u8] = &[0x1f, 0x20, 0x03, 0xd5];
const NOP_ARM: &[u8] = &[0x00, 0xf0, 0x20, 0xe3];

const TABLE: &[Target] = &[
    Target { build: "11b681f0f4ade956a112e09769917aed4d6c2b0e", offset: 0x58_4b29, expected: &[0x0f, 0x84, 0xf7, 0x00, 0x00, 0x00], replacement: NOP_X86 },
    Target { build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a", offset: 0x55_9888, expected: &[0xc8, 0x06, 0x00, 0x34], replacement: NOP_ARM64 },
    Target { build: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e", offset: 0x43_c044, expected: &[0x32, 0x00, 0x00, 0x0a], replacement: NOP_ARM },
    Target { build: "5dceb1d1188b0bede090e70987aa823161a08844", offset: 0x53_6548, expected: &[0x0f, 0x84, 0xe8, 0x00, 0x00, 0x00], replacement: NOP_X86 },
];

pub(crate) fn install(build: &Build, _: *mut c_void) -> bool {
    let Some(target) = TABLE.iter().find(|target| target.build == build.id) else {
        log::error("uplift: no catseye check address for this build");
        return false;
    };

    let Some(base) = image::base() else {
        log::error("uplift: the game library's base could not be found");
        return false;
    };

    if !image::holds(base, target.offset, target.expected) {
        log::error(&format!("uplift: the catseye check does not match this build's code (found {})", image::found(base, target.offset, target.expected.len())));
        return false;
    }

    if !image::patch(base, target.offset, target.replacement) {
        log::error("uplift: the catseye check could not be patched");
        return false;
    }

    true
}
