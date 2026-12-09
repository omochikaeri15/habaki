use std::{
    ffi::c_void,
    ptr,
    sync::{
        OnceLock,
        atomic::{AtomicPtr, Ordering},
    },
};

use proxy::{Build, image, jni::Vm, log, slots};

use crate::domains::{account::inquiry, banners::{special, tickets}, requests::transport, restart, services::{ads, sales}, views::webview};

use super::{report, screen};

type Step = unsafe extern "C" fn(*mut c_void) -> usize;
type Settle = unsafe extern "C" fn(*mut c_void);

struct Addresses {
    build: &'static str,
    process_slot: usize,
    process: usize,
    draw_slot: usize,
    draw: usize,
    ads: usize,
    ads_head: [u8; 16],
}

const TABLE: &[Addresses] = &[
    Addresses { build: "11b681f0f4ade956a112e09769917aed4d6c2b0e", process_slot: 0xc1_9b88, process: 0x7d_f2a0, draw_slot: 0xc1_9b90, draw: 0x7e_2520, ads: 0x81_4350, ads_head: [0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x53, 0x48, 0x83, 0xec, 0x18, 0x64, 0x48, 0x8b] },
    Addresses { build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a", process_slot: 0xb4_afe8, process: 0x76_b178, draw_slot: 0xb4_aff0, draw: 0x76_de48, ads: 0x79_d1ac, ads_head: [0xff, 0x03, 0x01, 0xd1, 0xfd, 0x7b, 0x01, 0xa9, 0xf5, 0x13, 0x00, 0xf9, 0xf4, 0x4f, 0x03, 0xa9] },
    Addresses { build: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e", process_slot: 0xa5_9a50, process: 0x68_5460, draw_slot: 0xa5_9a54, draw: 0x68_8580, ads: 0x6b_bda4, ads_head: [0xf0, 0x48, 0x2d, 0xe9, 0x10, 0xb0, 0x8d, 0xe2, 0x08, 0xd0, 0x4d, 0xe2, 0x94, 0x10, 0x9f, 0xe5] },
    Addresses { build: "5dceb1d1188b0bede090e70987aa823161a08844", process_slot: 0xc4_8730, process: 0x7c_0030, draw_slot: 0xc4_8734, draw: 0x7c_38c0, ads: 0x7f_94e0, ads_head: [0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x83, 0xec, 0x0c, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x5b, 0x81] },
];

struct Steps {
    process: Step,
    draw: Step,
    ads: Option<Settle>,
}

static STEPS: OnceLock<Steps> = OnceLock::new();
static VM: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());

pub(crate) fn install(build: &Build, vm: *mut c_void) {
    let Some(at) = TABLE.iter().find(|at| at.build == build.id) else {
        log::warn("offline: no frame addresses for this build; web pages close one frame late and a sale page the game opens by itself can lock the screen");
        return;
    };

    let Some(base) = image::base() else {
        log::warn("offline: the game library's base could not be found; web pages close one frame late and a sale page the game opens by itself can lock the screen");
        return;
    };

    let word = |offset: usize| unsafe { ((base + offset) as *const usize).read() };
    if word(at.process_slot) != base + at.process || word(at.draw_slot) != base + at.draw {
        log::warn("offline: the application's frame methods do not match; web pages close one frame late and a sale page the game opens by itself can lock the screen");
        return;
    }

    let ads = image::holds(base, at.ads, &at.ads_head).then(|| unsafe { std::mem::transmute::<usize, Settle>(base + at.ads) });
    if ads.is_none() {
        log::warn("offline: the ad completion routine does not match; a rewarded ad shows one odd frame");
    }
    let steps = Steps { process: unsafe { std::mem::transmute::<usize, Step>(base + at.process) }, draw: unsafe { std::mem::transmute::<usize, Step>(base + at.draw) }, ads };
    if STEPS.set(steps).is_err() {
        return;
    }
    VM.store(vm, Ordering::Release);

    let process = slots::write((base + at.process_slot) as *mut *const c_void, process_hook as Step as *const c_void);
    let draw = slots::write((base + at.draw_slot) as *mut *const c_void, draw_hook as Step as *const c_void);
    if !process || !draw {
        log::warn("offline: the application's frame methods could not be taken over; web pages close one frame late and a sale page the game opens by itself can lock the screen");
    }
}

unsafe extern "C" fn process_hook(app: *mut c_void) -> usize {
    sales::decline();
    screen::hasten();
    inquiry::hide();
    report::settle();
    restart::offer();
    let result = STEPS.get().map_or(0, |steps| unsafe { (steps.process)(app) });
    restart::settle();
    result
}

unsafe extern "C" fn draw_hook(app: *mut c_void) -> usize {
    let vm = VM.load(Ordering::Acquire);
    if !vm.is_null()
        && let Some(env) = Vm::new(vm).env()
    {
        webview::drain(env, transport::activity());
    }
    if ads::granted()
        && let Some((steps, app)) = STEPS.get().zip(screen::app())
        && let Some((settle, at)) = steps.ads.zip(screen::layout())
    {
        let ironsource = unsafe { ((app + at.ads) as *const *mut c_void).read() };
        if !ironsource.is_null() {
            unsafe { settle(ironsource) };
        }
    }
    screen::settle();
    screen::art();
    special::settle();
    inquiry::settle();
    inquiry::hide();
    tickets::settle();
    restart::before_draw();
    STEPS.get().map_or(0, |steps| unsafe { (steps.draw)(app) })
}
