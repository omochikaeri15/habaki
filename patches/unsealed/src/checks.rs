use std::ffi::c_void;

use proxy::{Build, image, log};

struct Patch {
    offset: usize,
    expected: &'static [u8],
    replacement: &'static [u8],
}

struct Target {
    build: &'static str,
    patches: &'static [Patch],
}

const EQUAL_X86: &[u8] = &[0xb8, 0x01, 0x00, 0x00, 0x00];
const EQUAL_ARM64: &[u8] = &[0x20, 0x00, 0x80, 0x52];
const EQUAL_ARM: &[u8] = &[0x01, 0x00, 0xa0, 0xe3];

const TABLE: &[Target] = &[
    Target {
        build: "11b681f0f4ade956a112e09769917aed4d6c2b0e",
        patches: &[
            Patch { offset: 0x33_9690, expected: &[0x0f, 0x84, 0x95, 0x00, 0x00, 0x00], replacement: &[0xe9, 0x96, 0x00, 0x00, 0x00, 0x90] },
            Patch { offset: 0x7f_e072, expected: &[0x0f, 0x84, 0x0c, 0x05, 0x00, 0x00], replacement: &[0xe9, 0x0d, 0x05, 0x00, 0x00, 0x90] },
            Patch { offset: 0x98_994f, expected: &[0xe8, 0xdc, 0x75, 0xa0, 0xff], replacement: EQUAL_X86 },
            Patch { offset: 0x98_ddf6, expected: &[0xe8, 0x35, 0x31, 0xa0, 0xff], replacement: EQUAL_X86 },
            Patch { offset: 0xa3_b45c, expected: &[0xe8, 0xcf, 0x5a, 0x95, 0xff], replacement: EQUAL_X86 },
        ],
    },
    Target {
        build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a",
        patches: &[
            Patch { offset: 0x33_8a18, expected: &[0x21, 0x05, 0x00, 0x54], replacement: &[0x1f, 0x20, 0x03, 0xd5] },
            Patch { offset: 0x78_7678, expected: &[0xe8, 0x23, 0x00, 0x34], replacement: &[0x1f, 0x01, 0x00, 0x14] },
            Patch { offset: 0x8e_828c, expected: &[0x2f, 0x92, 0xea, 0x97], replacement: EQUAL_ARM64 },
            Patch { offset: 0x8e_beb4, expected: &[0x25, 0x83, 0xea, 0x97], replacement: EQUAL_ARM64 },
            Patch { offset: 0x98_3d48, expected: &[0x80, 0x23, 0xe8, 0x97], replacement: EQUAL_ARM64 },
        ],
    },
    Target {
        build: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e",
        patches: &[
            Patch { offset: 0x1f_481c, expected: &[0x74, 0x00, 0x00, 0x0a], replacement: &[0x74, 0x00, 0x00, 0xea] },
            Patch { offset: 0x6a_3124, expected: &[0x44, 0x01, 0x00, 0x0a], replacement: &[0x44, 0x01, 0x00, 0xea] },
            Patch { offset: 0x83_232c, expected: &[0xf6, 0x7c, 0xe8, 0xeb], replacement: EQUAL_ARM },
            Patch { offset: 0x83_6228, expected: &[0x37, 0x6d, 0xe8, 0xeb], replacement: EQUAL_ARM },
            Patch { offset: 0x8e_1c50, expected: &[0xad, 0xbe, 0xe5, 0xeb], replacement: EQUAL_ARM },
        ],
    },
    Target {
        build: "5dceb1d1188b0bede090e70987aa823161a08844",
        patches: &[
            Patch { offset: 0x2c_3065, expected: &[0x74, 0x71], replacement: &[0xeb, 0x71] },
            Patch { offset: 0x7e_1440, expected: &[0x0f, 0x84, 0xbc, 0x05, 0x00, 0x00], replacement: &[0xe9, 0xbd, 0x05, 0x00, 0x00, 0x90] },
            Patch { offset: 0x99_67c1, expected: &[0xe8, 0x0a, 0x9f, 0x98, 0xff], replacement: EQUAL_X86 },
            Patch { offset: 0x99_c279, expected: &[0xe8, 0x52, 0x44, 0x98, 0xff], replacement: EQUAL_X86 },
            Patch { offset: 0xa5_8f28, expected: &[0xe8, 0xa3, 0x77, 0x8c, 0xff], replacement: EQUAL_X86 },
        ],
    },
];

pub(crate) fn install(build: &Build, _: *mut c_void) -> bool {
    let Some(target) = TABLE.iter().find(|target| target.build == build.id) else {
        log::error("unsealed: no pack check addresses for this build");
        return false;
    };

    let Some(base) = image::base() else {
        log::error("unsealed: the game library's base could not be found");
        return false;
    };

    if !target.patches.iter().all(|patch| image::holds(base, patch.offset, patch.expected)) {
        log::error("unsealed: the pack checks do not match this build's code");
        return false;
    }

    if !target.patches.iter().all(|patch| image::patch(base, patch.offset, patch.replacement)) {
        log::error("unsealed: the pack checks could not be patched completely");
        return false;
    }

    true
}
