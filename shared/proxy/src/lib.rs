#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
pub mod log;
mod note;
mod patch;

#[cfg(target_os = "android")]
pub use android::{Next, OnLoad, load, original};
pub use note::{Note, note, note_len};
pub use patch::{Build, Edit, File, Patch, Permission, Region};

#[macro_export]
macro_rules! patch {
    ($patch:path, $install:expr) => {
        #[used]
        #[unsafe(link_section = ".note.habaki")]
        static NOTE: $crate::Note<{ $crate::note_len(&$patch) }> = $crate::note(&$patch);

        #[cfg(target_os = "android")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn JNI_OnLoad(vm: *mut ::core::ffi::c_void, reserved: *mut ::core::ffi::c_void) -> i32 {
            match $crate::load(&$patch, vm, $install) {
                $crate::Next::Forward(original) => unsafe { original(vm, reserved) },
                $crate::Next::Return(code) => code,
            }
        }
    };
}
