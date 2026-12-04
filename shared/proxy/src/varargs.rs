use std::ffi::c_void;
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
use std::ptr;

#[cfg(target_arch = "x86_64")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VaList {
    gp_offset: u32,
    fp_offset: u32,
    overflow: *const u8,
    saved: *const u8,
}

#[cfg(target_arch = "aarch64")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VaList {
    stack: *const u8,
    gr_top: *const u8,
    vr_top: *const u8,
    gr_offs: i32,
    vr_offs: i32,
}

#[cfg(any(target_arch = "arm", target_arch = "x86"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VaList {
    stack: *const u8,
}

pub type Raw = *mut VaList;

pub struct Args(VaList);

pub enum Arg {
    Int(i32),
    Object(*mut c_void),
}

impl Arg {
    fn slot(&self) -> usize {
        match *self {
            Self::Int(value) => value as u32 as usize,
            Self::Object(object) => object as usize,
        }
    }
}

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn list<T>(args: &[Arg], run: impl FnOnce(Raw) -> T) -> T {
    let slots: Vec<usize> = args.iter().map(Arg::slot).collect();
    let mut list = VaList::over(&slots);
    run(&raw mut list)
}

#[cfg(any(target_arch = "arm", target_arch = "x86"))]
pub(crate) fn list<T>(args: &[Arg], run: impl FnOnce(Raw) -> T) -> T {
    let slots: Vec<usize> = args.iter().map(Arg::slot).collect();
    run(slots.as_ptr().cast_mut().cast())
}

#[cfg(target_arch = "x86_64")]
impl VaList {
    fn over(slots: &[usize]) -> Self {
        Self { gp_offset: 48, fp_offset: 176, overflow: slots.as_ptr().cast(), saved: ptr::null() }
    }
}

#[cfg(target_arch = "aarch64")]
impl VaList {
    fn over(slots: &[usize]) -> Self {
        Self { stack: slots.as_ptr().cast(), gr_top: ptr::null(), vr_top: ptr::null(), gr_offs: 0, vr_offs: 0 }
    }
}

#[allow(clippy::missing_safety_doc)]
impl Args {
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    pub unsafe fn new(list: Raw) -> Self {
        Self(unsafe { list.read() })
    }

    #[cfg(any(target_arch = "arm", target_arch = "x86"))]
    pub unsafe fn new(list: Raw) -> Self {
        Self(VaList { stack: list.cast_const().cast() })
    }

    pub unsafe fn object(&mut self) -> *mut c_void {
        unsafe { self.word().cast::<*mut c_void>().read() }
    }

    pub unsafe fn int(&mut self) -> i32 {
        unsafe { self.word().cast::<i32>().read() }
    }

    pub unsafe fn double(&mut self) -> f64 {
        unsafe { self.float().cast::<f64>().read() }
    }

    #[cfg(target_arch = "x86_64")]
    unsafe fn word(&mut self) -> *const u8 {
        if self.0.gp_offset < 48 {
            let at = unsafe { self.0.saved.add(self.0.gp_offset as usize) };
            self.0.gp_offset += 8;
            at
        } else {
            let at = self.0.overflow;
            self.0.overflow = unsafe { at.add(8) };
            at
        }
    }

    #[cfg(target_arch = "x86_64")]
    unsafe fn float(&mut self) -> *const u8 {
        if self.0.fp_offset < 176 {
            let at = unsafe { self.0.saved.add(self.0.fp_offset as usize) };
            self.0.fp_offset += 16;
            at
        } else {
            let at = self.0.overflow;
            self.0.overflow = unsafe { at.add(8) };
            at
        }
    }

    #[cfg(target_arch = "aarch64")]
    unsafe fn word(&mut self) -> *const u8 {
        if self.0.gr_offs < 0 {
            let at = unsafe { self.0.gr_top.offset(self.0.gr_offs as isize) };
            self.0.gr_offs += 8;
            at
        } else {
            let at = self.0.stack;
            self.0.stack = unsafe { at.add(8) };
            at
        }
    }

    #[cfg(target_arch = "aarch64")]
    unsafe fn float(&mut self) -> *const u8 {
        if self.0.vr_offs < 0 {
            let at = unsafe { self.0.vr_top.offset(self.0.vr_offs as isize) };
            self.0.vr_offs += 16;
            at
        } else {
            let at = self.0.stack;
            self.0.stack = unsafe { at.add(8) };
            at
        }
    }

    #[cfg(target_arch = "arm")]
    unsafe fn word(&mut self) -> *const u8 {
        let at = self.0.stack;
        self.0.stack = unsafe { at.add(4) };
        at
    }

    #[cfg(target_arch = "arm")]
    unsafe fn float(&mut self) -> *const u8 {
        let at = ((self.0.stack as usize + 7) & !7) as *const u8;
        self.0.stack = unsafe { at.add(8) };
        at
    }

    #[cfg(target_arch = "x86")]
    unsafe fn word(&mut self) -> *const u8 {
        let at = self.0.stack;
        self.0.stack = unsafe { at.add(4) };
        at
    }

    #[cfg(target_arch = "x86")]
    unsafe fn float(&mut self) -> *const u8 {
        let at = self.0.stack;
        self.0.stack = unsafe { at.add(8) };
        at
    }
}
