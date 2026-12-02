use proxy::{Build, log};

use super::image;

struct Target {
    build: &'static str,
    offset: usize,
    expected: &'static [u8],
    replacement: &'static [u8],
}

const RETURN_TRUE_X86: &[u8] = &[0xb8, 0x01, 0x00, 0x00, 0x00, 0xc3];
const RETURN_TRUE_ARM64: &[u8] = &[0x20, 0x00, 0x80, 0x52, 0xc0, 0x03, 0x5f, 0xd6];

const TABLE: &[Target] = &[
    Target {
        build: "11b681f0f4ade956a112e09769917aed4d6c2b0e",
        offset: 0x34_ad40,
        expected: &[0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x53, 0x48, 0x83, 0xec],
        replacement: RETURN_TRUE_X86,
    },
    Target {
        build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a",
        offset: 0x34_93f8,
        expected: &[0xff, 0x43, 0x01, 0xd1, 0xfd, 0x7b, 0x02, 0xa9],
        replacement: RETURN_TRUE_ARM64,
    },
];

pub(crate) fn install(build: &Build) {
    let Some(target) = TABLE.iter().find(|target| target.build == build.id) else {
        log::error("offline: no response-verification address for this build; the account chain will be refused");
        return;
    };

    let Some(base) = image::base() else {
        log::error("offline: the game library's base could not be found; the account chain will be refused");
        return;
    };

    if !image::holds(base, target.offset, target.expected) {
        log::error("offline: the response-verification code does not match; the account chain will be refused");
        return;
    }

    if !image::patch(base, target.offset, target.replacement) {
        log::error("offline: the response-verification check could not be patched");
    }
}
