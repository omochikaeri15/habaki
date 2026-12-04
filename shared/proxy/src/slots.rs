use std::{ffi::c_void, fs};

use libc::{_SC_PAGESIZE, PROT_EXEC, PROT_READ, PROT_WRITE, mprotect, sysconf};

use super::log;

#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub fn write(slot: *mut *const c_void, value: *const c_void) -> bool {
    let Ok(page) = usize::try_from(unsafe { sysconf(_SC_PAGESIZE) }) else {
        log::error("the page size could not be read for a table write");
        return false;
    };
    let start = (slot as usize & !(page - 1)) as *mut c_void;

    let Some(protection) = protection(slot as usize) else {
        log::error("a function table slot is not in any mapping");
        return false;
    };

    if unsafe { mprotect(start, page, PROT_READ | PROT_WRITE) } != 0 {
        log::error("a function table could not be made writable");
        return false;
    }

    unsafe { slot.write_volatile(value) };

    if unsafe { mprotect(start, page, protection) } != 0 {
        log::warn("a function table's protection could not be restored");
    }

    true
}

fn protection(addr: usize) -> Option<i32> {
    let maps = fs::read_to_string("/proc/self/maps").ok()?;

    maps.lines().find_map(|line| {
        let mut fields = line.split_whitespace();
        let (start, end) = fields.next()?.split_once('-')?;
        let range = usize::from_str_radix(start, 16).ok()?..usize::from_str_radix(end, 16).ok()?;
        let flags = fields.next()?.as_bytes();

        range.contains(&addr).then(|| {
            [(b'r', PROT_READ), (b'w', PROT_WRITE), (b'x', PROT_EXEC)]
                .iter()
                .zip(flags)
                .filter(|&(&(wanted, _), &flag)| wanted == flag)
                .fold(0, |all, (&(_, bit), _)| all | bit)
        })
    })
}
