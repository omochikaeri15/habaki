pub mod aes;
#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
pub mod apk;
#[cfg(target_os = "android")]
pub mod assets;
#[cfg(any(target_os = "android", test))]
mod block;
#[cfg(target_os = "android")]
pub mod cxx;
#[cfg(target_os = "android")]
pub mod dispatch;
#[cfg(target_os = "android")]
pub mod image;
#[cfg(target_os = "android")]
pub mod imports;
#[cfg(target_os = "android")]
pub mod jni;
#[cfg(any(target_os = "android", test))]
mod listing;
#[cfg(target_os = "android")]
pub mod log;
pub mod md5;
mod note;
#[cfg(target_os = "android")]
mod notice;
#[cfg(target_os = "android")]
pub mod packs;
mod patch;
pub mod report;
#[cfg(target_os = "android")]
pub mod save;
#[cfg(target_os = "android")]
pub mod slots;
#[cfg(target_os = "android")]
pub mod varargs;

#[cfg(target_os = "android")]
pub use android::{Member, Next, OnLoad, load, original, own_build_id};
pub use note::{Note, note, note_len, validate};
pub use patch::{Build, Edit, File, Language, Patch, Permission, Region, Text};

#[macro_export]
macro_rules! patch {
    ($patch:path, $install:expr) => {
        const _: () = $crate::validate(&[&$patch]);

        #[cfg(target_os = "android")]
        pub fn install(build: &$crate::Build, vm: *mut ::core::ffi::c_void) -> bool {
            let install: fn(&$crate::Build, *mut ::core::ffi::c_void) -> bool = $install;
            install(build, vm)
        }
    };
}

#[macro_export]
macro_rules! pack {
    ($($member:ident),+ $(,)?) => {
        #[used]
        #[unsafe(link_section = ".note.habaki")]
        static NOTE: $crate::Note<{ $crate::note_len(&[$(&$member::PATCH),+]) }> = $crate::note(&[$(&$member::PATCH),+]);

        #[cfg(target_os = "android")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn JNI_OnLoad(vm: *mut ::core::ffi::c_void, reserved: *mut ::core::ffi::c_void) -> i32 {
            match $crate::load(&[$($crate::Member { patch: &$member::PATCH, install: $member::install }),+], vm) {
                $crate::Next::Forward(original) => unsafe { original(vm, reserved) },
                $crate::Next::Return(code) => code,
            }
        }
    };
}
