use proxy::log;

type Release = unsafe extern "C" fn(usize);

#[repr(C)]
pub(crate) struct Text {
    capacity: usize,
    length: usize,
    data: *const u8,
}

impl Text {
    pub(crate) fn long(bytes: &[u8]) -> Self {
        Self { capacity: (bytes.len() + 1).next_multiple_of(16) | 1, length: bytes.len(), data: bytes.as_ptr() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Returned {
    pub(crate) object: usize,
    pub(crate) control: usize,
    spare: usize,
}

impl Returned {
    pub(crate) fn release(self) {
        if self.control == 0 {
            return;
        }

        let Some(shared) = proxy::original(c"_ZNSt6__ndk119__shared_weak_count16__release_sharedEv") else {
            log::warn("offline: the game's shared pointer release could not be found; a buffer leaks");
            return;
        };

        let release: Release = unsafe { std::mem::transmute::<*mut std::ffi::c_void, Release>(shared.as_ptr()) };
        unsafe { release(self.control) };
    }
}
