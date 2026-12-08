use std::{
    cmp::Ordering as Order,
    ptr,
    sync::{
        OnceLock,
        atomic::{AtomicU32, Ordering},
    },
};

use proxy::{Build, image, jni::{Env, Method, Object, Shared}, log, varargs::Args};

use crate::common::screen;

const LOCALIZE: &std::ffi::CStr = c"localize";
const LOCALIZE_SIGNATURE: &std::ffi::CStr = c"(Ljava/lang/String;)Ljava/lang/String;";
const BLANKED: [&str; 6] = ["autoSave_txt2", "autoSave_txt3", "autoSave_txt4", "autoSave_txt5", "autoSave_txt6", "autoSave_txt7"];

struct Patch {
    offset: usize,
    expected: &'static [u8],
    replacement: &'static [u8],
}

struct Button {
    list: usize,
    vtable: usize,
    shown: usize,
    storage: usize,
    callback: usize,
}

struct Target {
    build: &'static str,
    patches: &'static [Patch],
    qr: &'static [Patch],
    lower: &'static [Patch],
    loading: &'static [Patch],
    button: Button,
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
const QR: i32 = 3;
const ID: usize = 4 * WORD;
const HELD: usize = 5 * WORD;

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
        qr: &[Patch { offset: 0xa1_7391, expected: &[0x83, 0xf8, 0x04], replacement: &[0x83, 0xf8, 0x7f] }],
        lower: &[
            Patch { offset: 0xa0_a430, expected: &[0x81, 0xc1, 0x31, 0x02, 0x00, 0x00], replacement: &[0x81, 0xc1, 0x54, 0x02, 0x00, 0x00] },
            Patch { offset: 0xa0_a4f7, expected: &[0xb9, 0x31, 0x02, 0x00, 0x00], replacement: &[0xb9, 0x54, 0x02, 0x00, 0x00] },
        ],
        loading: &[Patch { offset: 0x7e_29f5, expected: &[0xe8, 0xb6, 0x26, 0xec, 0xff, 0x44, 0x0f, 0xb6, 0xe0], replacement: &[0xe8, 0xb6, 0x26, 0xec, 0xff, 0x45, 0x31, 0xe4, 0x90] }],
        button: Button { list: 0x2e40, vtable: 0xc2_5c38, shown: 0x65, storage: 0x30, callback: 0x50 },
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
        qr: &[Patch { offset: 0x96_4ad0, expected: &[0x1f, 0x11, 0x00, 0x71], replacement: &[0x1f, 0xfd, 0x01, 0x71] }],
        lower: &[
            Patch { offset: 0x95_9468, expected: &[0x22, 0xc5, 0x08, 0x11], replacement: &[0x22, 0x51, 0x09, 0x11] },
            Patch { offset: 0x95_94ec, expected: &[0x28, 0x46, 0x80, 0x52], replacement: &[0x88, 0x4a, 0x80, 0x52] },
        ],
        loading: &[Patch { offset: 0x76_eb0c, expected: &[0x16, 0xb5, 0xfb, 0x97, 0xf7, 0x03, 0x00, 0x2a, 0x01, 0x00, 0x00, 0x12], replacement: &[0x16, 0xb5, 0xfb, 0x97, 0xf7, 0x03, 0x1f, 0x2a, 0xe1, 0x03, 0x1f, 0x2a] }],
        button: Button { list: 0x2e40, vtable: 0xb5_7098, shown: 0x65, storage: 0x30, callback: 0x50 },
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
        qr: &[Patch { offset: 0x8b_e2c4, expected: &[0x04, 0x00, 0x50, 0xe3], replacement: &[0x7f, 0x00, 0x50, 0xe3] }],
        lower: &[
            Patch { offset: 0x8b_0a18, expected: &[0x31, 0x12, 0x00, 0xe3], replacement: &[0x54, 0x12, 0x00, 0xe3] },
            Patch { offset: 0x8b_0b0c, expected: &[0x31, 0x22, 0x00, 0xe3], replacement: &[0x54, 0x22, 0x00, 0xe3] },
        ],
        loading: &[Patch { offset: 0x68_8b84, expected: &[0x95, 0x45, 0xfb, 0xeb, 0x00, 0x70, 0xa0, 0xe1], replacement: &[0x95, 0x45, 0xfb, 0xeb, 0x00, 0x70, 0xa0, 0xe3] }],
        button: Button { list: 0x1eb8, vtable: 0xa5_faa8, shown: 0x45, storage: 0x28, callback: 0x38 },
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
        qr: &[Patch { offset: 0xa3_1367, expected: &[0x83, 0xf8, 0x04], replacement: &[0x83, 0xf8, 0x7f] }],
        lower: &[
            Patch { offset: 0xa2_29a2, expected: &[0x81, 0xc2, 0x31, 0x02, 0x00, 0x00], replacement: &[0x81, 0xc2, 0x54, 0x02, 0x00, 0x00] },
            Patch { offset: 0xa2_2a6c, expected: &[0xb8, 0x31, 0x02, 0x00, 0x00], replacement: &[0xb8, 0x54, 0x02, 0x00, 0x00] },
        ],
        loading: &[Patch { offset: 0x7c_3e16, expected: &[0xe8, 0xb5, 0xae, 0xea, 0xff, 0x0f, 0xb6, 0xf8], replacement: &[0xe8, 0xb5, 0xae, 0xea, 0xff, 0x31, 0xff, 0x90] }],
        button: Button { list: 0x1e68, vtable: 0xc4_e788, shown: 0x45, storage: 0x28, callback: 0x38 },
        texts: 0xc5_a9fc,
    },
];

static METHOD: OnceLock<Shared> = OnceLock::new();
static TEXTS: OnceLock<usize> = OnceLock::new();
static HIDDEN: OnceLock<(usize, &'static Button)> = OnceLock::new();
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
        log::warn("offline: the QR code button's code does not match; tapping it still opens the code");
    }

    if target.lower.iter().all(|patch| image::holds(base, patch.offset, patch.expected)) {
        if !target.lower.iter().all(|patch| image::patch(base, patch.offset, patch.replacement)) {
            log::warn("offline: the options page code could not be moved completely");
        }
    } else {
        log::warn("offline: the options page code's placement does not match; it stays where it is");
    }

    if target.loading.iter().all(|patch| image::holds(base, patch.offset, patch.expected)) {
        if !target.loading.iter().all(|patch| image::patch(base, patch.offset, patch.replacement)) {
            log::warn("offline: the inquiry code could not be hidden completely on the loading screen");
        }
    } else {
        log::warn("offline: the loading screen's inquiry code does not match; it stays shown there");
    }

    if HIDDEN.set((base, &target.button)).is_err() {
        log::warn("offline: the QR code button was located twice");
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

pub(crate) fn hide() {
    let Some(((base, button), app)) = HIDDEN.get().zip(screen::app()) else {
        return;
    };

    let Some(node) = find(unsafe { ((app + button.list + ROOT) as *const usize).read() }) else {
        return;
    };

    let held = unsafe { ((node + HELD) as *const usize).read() };
    if held == 0 {
        return;
    }

    let storage = held + button.storage;
    let callback = unsafe { ((held + button.callback) as *const usize).read() };
    if callback == storage && unsafe { (storage as *const usize).read() } == base + button.vtable {
        unsafe { ((held + button.shown) as *mut u8).write(0) };
    }
}

fn find(mut node: usize) -> Option<usize> {
    for _ in 0..DEPTH {
        if node == 0 {
            return None;
        }
        let next = match unsafe { ((node + ID) as *const i32).read() }.cmp(&QR) {
            Order::Greater => LEFT,
            Order::Less => RIGHT,
            Order::Equal => return Some(node),
        };
        node = unsafe { ((node + next) as *const usize).read() };
    }
    None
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
