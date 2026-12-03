use proxy::{Build, log};

use super::image;

struct Target {
    build: &'static str,
    offset: usize,
    expected: &'static [u8],
    replacement: &'static [u8],
}

const EMPTY_TABLE_X86: &[u8] = &[0x48, 0x8d, 0x47, 0x58, 0x48, 0x89, 0x47, 0x50, 0x31, 0xc0, 0x48, 0x89, 0x47, 0x58, 0x48, 0x89, 0x47, 0x60, 0xc3];
const EMPTY_TABLE_ARM64: &[u8] = &[0x08, 0x60, 0x01, 0x91, 0x08, 0x28, 0x00, 0xf9, 0x1f, 0x2c, 0x00, 0xf9, 0x1f, 0x30, 0x00, 0xf9, 0xc0, 0x03, 0x5f, 0xd6];

const TABLE: &[Target] = &[
    Target {
        build: "11b681f0f4ade956a112e09769917aed4d6c2b0e",
        offset: 0x66_89f0,
        expected: &[0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x53, 0x48, 0x81, 0xec],
        replacement: EMPTY_TABLE_X86,
    },
    Target {
        build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a",
        offset: 0x62_59e4,
        expected: &[0xfd, 0x7b, 0xba, 0xa9, 0xfc, 0x6f, 0x01, 0xa9, 0xfa, 0x67, 0x02, 0xa9, 0xf8, 0x5f, 0x03, 0xa9],
        replacement: EMPTY_TABLE_ARM64,
    },
];

pub(crate) fn install(build: &Build) {
    let Some(target) = TABLE.iter().find(|target| target.build == build.id) else {
        log::warn("offline: no item pack loader address for this build; the sales stay as they are");
        return;
    };

    let Some(base) = image::base() else {
        log::warn("offline: the game library's base could not be found; the sales stay as they are");
        return;
    };

    if !image::holds(base, target.offset, target.expected) {
        log::warn("offline: the item pack loader does not match; the sales stay as they are");
        return;
    }

    if !image::patch(base, target.offset, target.replacement) {
        log::warn("offline: the item pack loader could not be patched; the sales stay as they are");
    }
}
