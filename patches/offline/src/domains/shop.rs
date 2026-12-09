use proxy::{Build, image, log};

struct Edit {
    offset: usize,
    old: &'static [u8],
    new: &'static [u8],
}

struct Addresses {
    build: &'static str,
    charge: Edit,
    shown: Edit,
}

const TABLE: &[Addresses] = &[
    Addresses {
        build: "11b681f0f4ade956a112e09769917aed4d6c2b0e",
        charge: Edit { offset: 0x90_4bc1, old: &[0xbe, 0xf4, 0x01, 0x00, 0x00], new: &[0xbe, 0x00, 0x00, 0x00, 0x00] },
        shown: Edit { offset: 0x91_aff9, old: &[0x0f, 0x8e, 0x7a, 0x55, 0x00, 0x00], new: &[0x66, 0x0f, 0x1f, 0x44, 0x00, 0x00] },
    },
    Addresses {
        build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a",
        charge: Edit { offset: 0x86_feb8, old: &[0x81, 0x3e, 0x80, 0x52], new: &[0x01, 0x00, 0x80, 0x52] },
        shown: Edit { offset: 0x88_9360, old: &[0x4b, 0x41, 0x00, 0x54], new: &[0x1f, 0x20, 0x03, 0xd5] },
    },
    Addresses {
        build: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e",
        charge: Edit { offset: 0x7a_cbc8, old: &[0x7d, 0x1f, 0xa0, 0xe3], new: &[0x00, 0x10, 0xa0, 0xe3] },
        shown: Edit { offset: 0x7c_34e0, old: &[0x02, 0x0f, 0x00, 0xba], new: &[0x00, 0xf0, 0x20, 0xe3] },
    },
    Addresses {
        build: "5dceb1d1188b0bede090e70987aa823161a08844",
        charge: Edit { offset: 0x90_31f7, old: &[0xc7, 0x44, 0x24, 0x04, 0xf4, 0x01, 0x00, 0x00], new: &[0xc7, 0x44, 0x24, 0x04, 0x00, 0x00, 0x00, 0x00] },
        shown: Edit { offset: 0x91_e37c, old: &[0x0f, 0x8e, 0x0e, 0x4f, 0x00, 0x00], new: &[0x66, 0x0f, 0x1f, 0x44, 0x00, 0x00] },
    },
];

pub(crate) fn install(build: &Build) {
    let Some(at) = TABLE.iter().find(|at| at.build == build.id) else {
        log::warn("offline: no item shop addresses for this build; a shop item priced 0 still takes and shows 500 Cat Food");
        return;
    };

    let Some(base) = image::base() else {
        log::warn("offline: the game library's base could not be found; a shop item priced 0 still takes and shows 500 Cat Food");
        return;
    };

    let edits = [&at.charge, &at.shown];
    if !edits.iter().all(|edit| image::holds(base, edit.offset, edit.old)) {
        log::warn("offline: the item shop's code does not match; a shop item priced 0 still takes and shows 500 Cat Food");
        return;
    }

    if !edits.iter().all(|edit| image::patch(base, edit.offset, edit.new)) {
        log::error("offline: the item shop could not be patched; a shop item priced 0 may still take or show 500 Cat Food");
    }
}
