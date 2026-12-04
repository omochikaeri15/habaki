use proxy::{Build, log};

use super::image;

struct Patch {
    offset: usize,
    expected: &'static [u8],
    replacement: &'static [u8],
}

struct Target {
    build: &'static str,
    patches: &'static [Patch],
}

const TABLE: &[Target] = &[
    Target {
        build: "11b681f0f4ade956a112e09769917aed4d6c2b0e",
        patches: &[
            Patch { offset: 0x33_9690, expected: &[0x0f, 0x84, 0x95, 0x00, 0x00, 0x00], replacement: &[0xe9, 0x96, 0x00, 0x00, 0x00, 0x90] },
            Patch { offset: 0x7f_e072, expected: &[0x0f, 0x84, 0x0c, 0x05, 0x00, 0x00], replacement: &[0xe9, 0x0d, 0x05, 0x00, 0x00, 0x90] },
        ],
    },
    Target {
        build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a",
        patches: &[
            Patch { offset: 0x33_8a18, expected: &[0x21, 0x05, 0x00, 0x54], replacement: &[0x1f, 0x20, 0x03, 0xd5] },
            Patch { offset: 0x78_7678, expected: &[0xe8, 0x23, 0x00, 0x34], replacement: &[0x1f, 0x01, 0x00, 0x14] },
        ],
    },
    Target {
        build: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e",
        patches: &[
            Patch { offset: 0x1f_481c, expected: &[0x74, 0x00, 0x00, 0x0a], replacement: &[0x74, 0x00, 0x00, 0xea] },
            Patch { offset: 0x6a_3124, expected: &[0x44, 0x01, 0x00, 0x0a], replacement: &[0x44, 0x01, 0x00, 0xea] },
        ],
    },
    Target {
        build: "5dceb1d1188b0bede090e70987aa823161a08844",
        patches: &[
            Patch { offset: 0x2c_3065, expected: &[0x74, 0x71], replacement: &[0xeb, 0x71] },
            Patch { offset: 0x7e_1440, expected: &[0x0f, 0x84, 0xbc, 0x05, 0x00, 0x00], replacement: &[0xe9, 0xbd, 0x05, 0x00, 0x00, 0x90] },
        ],
    },
];

pub(crate) fn install(build: &Build) {
    let Some(target) = TABLE.iter().find(|target| target.build == build.id) else {
        log::warn("offline: no download size check address for this build; replaced packs may be refused");
        return;
    };

    let Some(base) = image::base() else {
        log::warn("offline: the game library's base could not be found; replaced packs may be refused");
        return;
    };

    if !target.patches.iter().all(|patch| image::holds(base, patch.offset, patch.expected)) {
        log::warn("offline: the pack checks do not match; replaced packs may be refused");
        return;
    }

    if !target.patches.iter().all(|patch| image::patch(base, patch.offset, patch.replacement)) {
        log::warn("offline: the pack checks could not be patched completely");
    }
}
