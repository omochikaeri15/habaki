use std::ffi::{CStr, CString, c_char, c_int};

#[link(name = "log")]
unsafe extern "C" {
    fn __android_log_write(priority: c_int, tag: *const c_char, text: *const c_char) -> c_int;
}

const TAG: &CStr = c"Habaki";
const INFO: c_int = 4;
const WARN: c_int = 5;
const ERROR: c_int = 6;

pub(crate) fn info(text: &str) {
    write(INFO, text);
}

pub(crate) fn warn(text: &str) {
    write(WARN, text);
}

pub(crate) fn error(text: &str) {
    write(ERROR, text);
}

fn write(priority: c_int, text: &str) {
    if let Ok(text) = CString::new(text) {
        unsafe { __android_log_write(priority, TAG.as_ptr(), text.as_ptr()) };
    }
}
