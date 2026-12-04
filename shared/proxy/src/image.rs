use std::{ffi::c_void, mem, ptr, slice};

use libc::{_SC_PAGESIZE, Dl_info, PROT_EXEC, PROT_READ, PROT_WRITE, dladdr, mprotect, sysconf};
use super::{log, original};

pub fn base() -> Option<usize> {
    let symbol = original(c"JNI_OnLoad")?;
    let mut info: Dl_info = unsafe { mem::zeroed() };

    (unsafe { dladdr(symbol.as_ptr(), &raw mut info) } != 0 && !info.dli_fbase.is_null()).then_some(info.dli_fbase as usize)
}

pub fn holds(base: usize, offset: usize, expected: &[u8]) -> bool {
    let found = unsafe { slice::from_raw_parts((base + offset) as *const u8, expected.len()) };
    found == expected
}

pub fn detour(base: usize, offset: usize, expected: &[u8], target: usize) -> bool {
    let jump = jump(target);
    jump.len() <= expected.len() && holds(base, offset, expected) && patch(base, offset, &jump)
}

#[cfg(target_arch = "x86_64")]
fn jump(target: usize) -> Vec<u8> {
    [&[0xff, 0x25, 0x00, 0x00, 0x00, 0x00][..], &(target as u64).to_le_bytes()].concat()
}

#[cfg(target_arch = "aarch64")]
fn jump(target: usize) -> Vec<u8> {
    [&[0x50, 0x00, 0x00, 0x58, 0x00, 0x02, 0x1f, 0xd6][..], &(target as u64).to_le_bytes()].concat()
}

#[cfg(target_arch = "arm")]
fn jump(target: usize) -> Vec<u8> {
    [&[0x04, 0xf0, 0x1f, 0xe5][..], &(target as u32).to_le_bytes()].concat()
}

#[cfg(target_arch = "x86")]
fn jump(target: usize) -> Vec<u8> {
    [&[0x68][..], &(target as u32).to_le_bytes(), &[0xc3]].concat()
}

pub fn patch(base: usize, offset: usize, bytes: &[u8]) -> bool {
    let addr = base + offset;

    let Ok(page) = usize::try_from(unsafe { sysconf(_SC_PAGESIZE) }) else {
        log::error("the page size could not be read for a patch");
        return false;
    };

    let start = addr & !(page - 1);
    let end = (addr + bytes.len()).next_multiple_of(page);
    let span = end - start;

    if unsafe { mprotect(start as *mut c_void, span, PROT_READ | PROT_WRITE | PROT_EXEC) } != 0 {
        log::error("a code page could not be made writable for a patch");
        return false;
    }

    unsafe { ptr::copy_nonoverlapping(bytes.as_ptr(), addr as *mut u8, bytes.len()) };
    flush_instructions(addr, addr + bytes.len());

    if unsafe { mprotect(start as *mut c_void, span, PROT_READ | PROT_EXEC) } != 0 {
        log::warn("a patched code page's protection could not be restored");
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
        log::warn("the instruction cache could not be flushed after a patch");
    }
}

#[cfg(not(any(target_arch = "aarch64", target_arch = "arm")))]
fn flush_instructions(_: usize, _: usize) {}
