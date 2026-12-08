use std::{
    collections::VecDeque,
    ffi::{CStr, CString, c_char, c_int},
    sync::{Mutex, MutexGuard, PoisonError},
};

#[link(name = "log")]
unsafe extern "C" {
    fn __android_log_write(priority: c_int, tag: *const c_char, text: *const c_char) -> c_int;
}

const TAG: &CStr = c"Habaki";
const INFO: c_int = 4;
const WARN: c_int = 5;
const ERROR: c_int = 6;
const KEPT: usize = 16;

static PROBLEMS: Mutex<Option<VecDeque<String>>> = Mutex::new(None);

pub fn info(text: &str) {
    write(INFO, text);
}

pub fn warn(text: &str) {
    write(WARN, text);
    keep(text);
}

pub fn error(text: &str) {
    write(ERROR, text);
    keep(text);
}

pub(crate) fn capture<T>(work: impl FnOnce() -> T) -> (T, Vec<String>) {
    *problems() = Some(VecDeque::new());
    let result = work();
    let kept = problems().take().map(Vec::from).unwrap_or_default();

    (result, kept)
}

fn keep(text: &str) {
    if let Some(kept) = problems().as_mut() {
        if kept.len() == KEPT {
            kept.pop_front();
        }
        kept.push_back(text.to_owned());
    }
}

fn problems() -> MutexGuard<'static, Option<VecDeque<String>>> {
    PROBLEMS.lock().unwrap_or_else(PoisonError::into_inner)
}

fn write(priority: c_int, text: &str) {
    if let Ok(text) = CString::new(text) {
        unsafe { __android_log_write(priority, TAG.as_ptr(), text.as_ptr()) };
    }
}
