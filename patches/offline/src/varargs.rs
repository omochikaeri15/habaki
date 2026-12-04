use std::ffi::c_void;

#[cfg(target_arch = "x86_64")]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct VaList {
    gp_offset: u32,
    fp_offset: u32,
    overflow: *const u8,
    saved: *const u8,
}

#[cfg(target_arch = "aarch64")]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct VaList {
    stack: *const u8,
    gr_top: *const u8,
    vr_top: *const u8,
    gr_offs: i32,
    vr_offs: i32,
}

#[cfg(any(target_arch = "arm", target_arch = "x86"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct VaList {
    stack: *const u8,
}

pub(crate) type Raw = *mut VaList;

pub(crate) struct Args(VaList);

impl Args {
    pub(crate) unsafe fn new(list: Raw) -> Self {
        Self(unsafe { list.read() })
    }

    pub(crate) unsafe fn object(&mut self) -> *mut c_void {
        unsafe { self.word().cast::<*mut c_void>().read() }
    }

    pub(crate) unsafe fn int(&mut self) -> i32 {
        unsafe { self.word().cast::<i32>().read() }
    }

    pub(crate) unsafe fn double(&mut self) -> f64 {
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
