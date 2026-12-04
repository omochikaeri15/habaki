use std::{ffi::c_void, mem, ptr, slice};

use libc::{_SC_PAGESIZE, Dl_info, PROT_EXEC, PROT_READ, PROT_WRITE, dladdr, mprotect, sysconf};
use proxy::log;

pub(crate) fn base() -> Option<usize> {
    let symbol = proxy::original(c"JNI_OnLoad")?;
    let mut info: Dl_info = unsafe { mem::zeroed() };

    (unsafe { dladdr(symbol.as_ptr(), &raw mut info) } != 0 && !info.dli_fbase.is_null()).then_some(info.dli_fbase as usize)
}

pub(crate) fn holds(base: usize, offset: usize, expected: &[u8]) -> bool {
    let found = unsafe { slice::from_raw_parts((base + offset) as *const u8, expected.len()) };
    found == expected
}

pub(crate) fn patch(base: usize, offset: usize, bytes: &[u8]) -> bool {
    let addr = base + offset;

    let Ok(page) = usize::try_from(unsafe { sysconf(_SC_PAGESIZE) }) else {
        log::error("offline: the page size could not be read");
        return false;
    };

    let start = addr & !(page - 1);
    let end = (addr + bytes.len()).next_multiple_of(page);
    let span = end - start;

    if unsafe { mprotect(start as *mut c_void, span, PROT_READ | PROT_WRITE | PROT_EXEC) } != 0 {
        log::error("offline: a code page could not be made writable");
        return false;
    }

    unsafe { ptr::copy_nonoverlapping(bytes.as_ptr(), addr as *mut u8, bytes.len()) };
    flush_instructions(addr, addr + bytes.len());

    if unsafe { mprotect(start as *mut c_void, span, PROT_READ | PROT_EXEC) } != 0 {
        log::warn("offline: a code page's protection could not be restored");
    }

    true
}

#[cfg(target_arch = "aarch64")]
fn flush_instructions(start: usize, end: usize) {
    use std::arch::asm;

    let ctr: u64;
    unsafe { asm!("mrs {}, ctr_el0", out(reg) ctr, options(nomem, nostack)) };
    let data_line = 4usize << ((ctr >> 16) & 0xf);
    let code_line = 4usize << (ctr & 0xf);

    let mut at = start & !(data_line - 1);
    while at < end {
        unsafe { asm!("dc cvau, {}", in(reg) at, options(nostack)) };
        at += data_line;
    }
    unsafe { asm!("dsb ish", options(nostack)) };

    let mut at = start & !(code_line - 1);
    while at < end {
        unsafe { asm!("ic ivau, {}", in(reg) at, options(nostack)) };
        at += code_line;
    }
    unsafe { asm!("dsb ish", "isb", options(nostack)) };
}

#[cfg(target_arch = "arm")]
fn flush_instructions(start: usize, end: usize) {
    const CACHEFLUSH: libc::c_long = 0x0f_0002;
    if unsafe { libc::syscall(CACHEFLUSH, start, end, 0) } != 0 {
        log::warn("offline: the instruction cache could not be flushed");
    }
}

#[cfg(not(any(target_arch = "aarch64", target_arch = "arm")))]
fn flush_instructions(_: usize, _: usize) {}
