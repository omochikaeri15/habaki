use std::{ffi::CStr, slice};

const WORD: usize = size_of::<usize>();
const LONG: u8 = 1;

#[repr(C)]
pub(crate) struct Text([usize; 3]);

impl Text {
    pub(crate) const EMPTY: Self = Self([0; 3]);

    pub(crate) fn borrowed(text: &'static CStr) -> Self {
        let length = text.to_bytes().len();
        Self([(length + 1).next_multiple_of(2) | usize::from(LONG), length, text.as_ptr() as usize])
    }
}

pub(crate) fn bytes(text: usize) -> &'static [u8] {
    let first = unsafe { (text as *const u8).read() };

    if first & LONG == 0 {
        return unsafe { slice::from_raw_parts((text + 1) as *const u8, usize::from(first >> 1)) };
    }

    let (length, data) = unsafe { (((text + WORD) as *const usize).read(), ((text + 2 * WORD) as *const *const u8).read()) };
    if data.is_null() { &[] } else { unsafe { slice::from_raw_parts(data, length) } }
}
