use std::{ptr, sync::OnceLock};

use proxy::{Build, log};

use super::{
    image,
    jni::{Env, Method, Object, Shared},
    varargs::Args,
};

const LOCALIZE: &std::ffi::CStr = c"localize";
const LOCALIZE_SIGNATURE: &std::ffi::CStr = c"(Ljava/lang/String;)Ljava/lang/String;";
const BLANKED: [&str; 6] = ["autoSave_txt2", "autoSave_txt3", "autoSave_txt4", "autoSave_txt5", "autoSave_txt6", "autoSave_txt7"];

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
            Patch { offset: 0xa0_f290, expected: &[0x7f, 0x56], replacement: &[0xeb, 0x56] },
            Patch { offset: 0xa0_a591, expected: &[0x7f, 0x20], replacement: &[0xeb, 0x20] },
            Patch { offset: 0xa0_f8e9, expected: &[0xe8, 0x12, 0x82, 0x97, 0xff], replacement: &[0x31, 0xc0, 0x90, 0x90, 0x90] },
            Patch { offset: 0xa0_f905, expected: &[0x74, 0x43], replacement: &[0xeb, 0x43] },
            Patch { offset: 0xa0_f5b8, expected: &[0x48, 0x83, 0xf3, 0x01], replacement: &[0xb3, 0x01, 0x90, 0x90] },
        ],
    },
    Target {
        build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a",
        patches: &[
            Patch { offset: 0x95_dbe8, expected: &[0x4c, 0x02, 0x00, 0x54], replacement: &[0x12, 0x00, 0x00, 0x14] },
            Patch { offset: 0x95_9590, expected: &[0x0c, 0x01, 0x00, 0x54], replacement: &[0x08, 0x00, 0x00, 0x14] },
            Patch { offset: 0x95_e248, expected: &[0xb9, 0x96, 0xe8, 0x97], replacement: &[0xe0, 0x03, 0x1f, 0x2a] },
            Patch { offset: 0x95_e264, expected: &[0x60, 0x02, 0x00, 0x36], replacement: &[0x13, 0x00, 0x00, 0x14] },
            Patch { offset: 0x95_df04, expected: &[0x35, 0x01, 0x40, 0xd2], replacement: &[0x35, 0x00, 0x80, 0xd2] },
        ],
    },
];

static METHOD: OnceLock<Shared> = OnceLock::new();

pub(crate) fn install(build: &Build) {
    let Some(target) = TABLE.iter().find(|target| target.build == build.id) else {
        log::warn("offline: no inquiry code addresses for this build; its screen stays as it is");
        return;
    };

    let Some(base) = image::base() else {
        log::warn("offline: the game library's base could not be found; the inquiry code screen stays as it is");
        return;
    };

    if !target.patches.iter().all(|patch| image::holds(base, patch.offset, patch.expected)) {
        log::warn("offline: the inquiry code screen's code does not match; it stays as it is");
        return;
    }

    for patch in target.patches {
        if !image::patch(base, patch.offset, patch.replacement) {
            log::warn("offline: the inquiry code screen could not be patched completely");
            return;
        }
    }
}

pub(crate) fn attach(env: Env, activity: Object) {
    METHOD.get_or_init(|| {
        let method = env.class_of(activity).and_then(|class| env.method(class, LOCALIZE, LOCALIZE_SIGNATURE));
        if method.is_none() {
            log::warn("offline: MyActivity.localize could not be resolved; the inquiry code texts stay");
        }
        Shared(method.unwrap_or(ptr::null_mut()))
    });
}

pub(crate) fn localize(env: Env, method: Method, mut args: Args) -> Option<Object> {
    let known = METHOD.get()?;
    if known.0.is_null() || known.0 != method {
        return None;
    }

    let key = env.read_string(unsafe { args.object() })?;
    BLANKED.iter().any(|prefix| key.starts_with(prefix)).then(|| env.string(""))
}
