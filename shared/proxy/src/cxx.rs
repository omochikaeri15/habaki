use super::{log, original};

type Release = unsafe extern "C" fn(usize);

#[repr(C)]
pub struct Text {
    capacity: usize,
    length: usize,
    data: *const u8,
}

impl Text {
    pub fn long(bytes: &[u8]) -> Self {
        Self { capacity: (bytes.len() + 1).next_multiple_of(16) | 1, length: bytes.len(), data: bytes.as_ptr() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Returned {
    pub object: usize,
    pub control: usize,
    spare: usize,
}

impl Returned {
    pub fn release(self) {
        if self.control == 0 {
            return;
        }

        let Some(shared) = original(c"_ZNSt6__ndk119__shared_weak_count16__release_sharedEv") else {
            log::warn("the game's shared pointer release could not be found; a buffer leaks");
            return;
        };

        let release: Release = unsafe { std::mem::transmute::<*mut std::ffi::c_void, Release>(shared.as_ptr()) };
        unsafe { release(self.control) };
    }
}
