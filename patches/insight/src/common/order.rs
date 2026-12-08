use std::{ptr, slice};

const WORD: usize = size_of::<usize>();
const KEY: usize = size_of::<i32>();
const COMMON: usize = 10;
const ADDED: [i32; 2] = [13, 14];
const TRAITLESS: i32 = 9;

pub(crate) struct Splice {
    vector: usize,
    at: usize,
}

pub(crate) fn splice(vector: usize) -> Option<Splice> {
    let read = |offset: usize| unsafe { ((vector + offset) as *const usize).read() };
    let (begin, end, capacity) = (read(0), read(WORD), read(2 * WORD));

    if begin == 0 || end.wrapping_sub(begin) != COMMON * KEY || capacity.wrapping_sub(begin) < (COMMON + ADDED.len()) * KEY {
        return None;
    }

    let keys = unsafe { slice::from_raw_parts_mut(begin as *mut i32, COMMON + ADDED.len()) };
    let at = keys[..COMMON].iter().position(|&key| key == TRAITLESS)?;

    if keys[..COMMON].iter().any(|key| ADDED.contains(key)) {
        return None;
    }

    keys.copy_within(at..COMMON, at + ADDED.len());
    keys[at..at + ADDED.len()].copy_from_slice(&ADDED);
    unsafe { ptr::write_volatile((vector + WORD) as *mut usize, begin + (COMMON + ADDED.len()) * KEY) };

    Some(Splice { vector, at })
}

impl Drop for Splice {
    fn drop(&mut self) {
        let begin = unsafe { (self.vector as *const usize).read() };
        let keys = unsafe { slice::from_raw_parts_mut(begin as *mut i32, COMMON + ADDED.len()) };

        keys.copy_within(self.at + ADDED.len().., self.at);
        unsafe { ptr::write_volatile((self.vector + WORD) as *mut usize, begin + COMMON * KEY) };
    }
}
