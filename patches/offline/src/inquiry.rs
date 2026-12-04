use std::{
    ptr,
    sync::{
        OnceLock,
        atomic::{AtomicU32, Ordering},
    },
};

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
    qr: &'static [Patch],
    texts: usize,
}

const EVERY: u32 = 30;
const WORD: usize = size_of::<usize>();
const ROOT: usize = WORD;
const LEFT: usize = 0;
const RIGHT: usize = WORD;
const KEY: usize = 4 * WORD;
const VALUE: usize = KEY + 3 * WORD;
const DEPTH: usize = 64;
const LONG: u8 = 1;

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
        qr: &[
            Patch { offset: 0xa0_8bf4, expected: &[0xbe, 0x01, 0x00, 0x00, 0x00], replacement: &[0x31, 0xf6, 0x90, 0x90, 0x90] },
            Patch { offset: 0xa1_7391, expected: &[0x83, 0xf8, 0x04], replacement: &[0x83, 0xf8, 0x7f] },
        ],
        texts: 0xc3_dfd0,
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
        qr: &[
            Patch { offset: 0x95_82e4, expected: &[0x21, 0x00, 0x80, 0x52], replacement: &[0xe1, 0x03, 0x1f, 0x2a] },
            Patch { offset: 0x96_4ad0, expected: &[0x1f, 0x11, 0x00, 0x71], replacement: &[0x1f, 0xfd, 0x01, 0x71] },
        ],
        texts: 0xb6_f510,
    },
    Target {
        build: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e",
        patches: &[
            Patch { offset: 0x8b_5acc, expected: &[0x11, 0x00, 0x00, 0xca], replacement: &[0x11, 0x00, 0x00, 0xea] },
            Patch { offset: 0x8b_0bac, expected: &[0x06, 0x00, 0x00, 0xca], replacement: &[0x06, 0x00, 0x00, 0xea] },
            Patch { offset: 0x8b_614c, expected: &[0x43, 0x43, 0xe6, 0xeb], replacement: &[0x00, 0x00, 0xa0, 0xe3] },
            Patch { offset: 0x8b_616c, expected: &[0x10, 0x00, 0x00, 0x0a], replacement: &[0x10, 0x00, 0x00, 0xea] },
            Patch { offset: 0x8b_5d98, expected: &[0x01, 0x40, 0x20, 0xe2], replacement: &[0x01, 0x40, 0xa0, 0xe3] },
        ],
        qr: &[
            Patch { offset: 0x8a_f0ac, expected: &[0x01, 0x10, 0xa0, 0xe3], replacement: &[0x00, 0x10, 0xa0, 0xe3] },
            Patch { offset: 0x8b_e2c4, expected: &[0x04, 0x00, 0x50, 0xe3], replacement: &[0x7f, 0x00, 0x50, 0xe3] },
        ],
        texts: 0xa6_bcd4,
    },
    Target {
        build: "5dceb1d1188b0bede090e70987aa823161a08844",
        patches: &[
            Patch { offset: 0xa2_822e, expected: &[0x7f, 0x4a], replacement: &[0xeb, 0x4a] },
            Patch { offset: 0xa2_2b20, expected: &[0x7f, 0x27], replacement: &[0xeb, 0x27] },
            Patch { offset: 0xa2_8824, expected: &[0xe8, 0x47, 0xe2, 0x8e, 0xff], replacement: &[0x31, 0xc0, 0x90, 0x90, 0x90] },
            Patch { offset: 0xa2_8846, expected: &[0x74, 0x46], replacement: &[0xeb, 0x46] },
            Patch { offset: 0xa2_84e8, expected: &[0x83, 0xf0, 0x01], replacement: &[0xb0, 0x01, 0x90] },
        ],
        qr: &[
            Patch { offset: 0xa2_0bc7, expected: &[0xc7, 0x44, 0x24, 0x04, 0x01, 0x00, 0x00, 0x00], replacement: &[0xc7, 0x44, 0x24, 0x04, 0x00, 0x00, 0x00, 0x00] },
            Patch { offset: 0xa3_1367, expected: &[0x83, 0xf8, 0x04], replacement: &[0x83, 0xf8, 0x7f] },
        ],
        texts: 0xc5_a9fc,
    },
];

static METHOD: OnceLock<Shared> = OnceLock::new();
static TEXTS: OnceLock<usize> = OnceLock::new();
static FRAMES: AtomicU32 = AtomicU32::new(0);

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

    if target.qr.iter().all(|patch| image::holds(base, patch.offset, patch.expected)) {
        if !target.qr.iter().all(|patch| image::patch(base, patch.offset, patch.replacement)) {
            log::warn("offline: the QR code button could not be patched completely");
        }
    } else {
        log::warn("offline: the QR code button's code does not match; the button stays");
    }

    if TEXTS.set(base + target.texts).is_err() {
        log::warn("offline: the text table was located twice");
    }
}

pub(crate) fn settle() {
    if !FRAMES.fetch_add(1, Ordering::AcqRel).is_multiple_of(EVERY) {
        return;
    }

    let Some(&map) = TEXTS.get() else {
        return;
    };

    let root = unsafe { ((map + ROOT) as *const usize).read() };
    let mut stack = vec![root];
    let mut visited = 0usize;
    while let Some(node) = stack.pop() {
        if node == 0 {
            continue;
        }
        visited += 1;
        if visited > 1 << 16 || stack.len() > DEPTH {
            log::warn("offline: the text table does not look like a map; its texts stay");
            return;
        }
        if BLANKED.iter().any(|key| key_at(node) == Some(key.as_bytes())) {
            unsafe { ((node + VALUE) as *mut u8).write(0) };
        }
        stack.push(unsafe { ((node + LEFT) as *const usize).read() });
        stack.push(unsafe { ((node + RIGHT) as *const usize).read() });
    }
}

fn key_at(node: usize) -> Option<&'static [u8]> {
    let head = unsafe { ((node + KEY) as *const u8).read() };
    let (data, length) = if head & LONG == 0 {
        (node + KEY + 1, usize::from(head >> 1))
    } else {
        unsafe { (((node + KEY + 2 * WORD) as *const usize).read(), ((node + KEY + WORD) as *const usize).read()) }
    };
    (data != 0 && length < 64).then(|| unsafe { std::slice::from_raw_parts(data as *const u8, length) })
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
