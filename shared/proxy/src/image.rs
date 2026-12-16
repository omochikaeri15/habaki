use std::{ffi::c_void, fmt::Write, io, mem, ptr, slice};

use libc::{MAP_ANONYMOUS, MAP_FAILED, MAP_PRIVATE, _SC_PAGESIZE, Dl_info, PROT_EXEC, PROT_READ, PROT_WRITE, dladdr, mmap, mprotect, munmap, sysconf};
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

pub fn found(base: usize, offset: usize, length: usize) -> String {
    let bytes = unsafe { slice::from_raw_parts((base + offset) as *const u8, length) };

    bytes.iter().fold(String::with_capacity(length * 2), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}

pub fn detour(base: usize, offset: usize, expected: &[u8], target: usize) -> bool {
    let entry = jump(target);
    entry.len() <= expected.len() && holds(base, offset, expected) && patch(base, offset, &entry)
}

pub fn hook(base: usize, offset: usize, expected: &[u8], length: usize, target: usize) -> Option<usize> {
    let entry = jump(target);

    if length < entry.len() || length > expected.len() || !holds(base, offset, expected) {
        return None;
    }

    let trampoline = executable(&[&expected[..length], &jump(base + offset + length)].concat())?;
    patch(base, offset, &entry).then_some(trampoline)
}

pub fn divert(base: usize, offset: usize, expected: &[u8], code: &[u8]) -> bool {
    jump(0).len() <= expected.len() && holds(base, offset, expected) && executable(code).is_some_and(|stub| patch(base, offset, &jump(stub)))
}

fn executable(code: &[u8]) -> Option<usize> {
    let memory = unsafe { mmap(ptr::null_mut(), code.len(), PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0) };

    if memory == MAP_FAILED {
        log::error(&format!("no memory could be mapped for a hook's trampoline: {}", io::Error::last_os_error()));
        return None;
    }

    unsafe { ptr::copy_nonoverlapping(code.as_ptr(), memory.cast::<u8>(), code.len()) };

    if unsafe { mprotect(memory, code.len(), PROT_READ | PROT_EXEC) } != 0 {
        log::error(&format!("a hook's trampoline could not be made executable: {}", io::Error::last_os_error()));
        unsafe { munmap(memory, code.len()) };
        return None;
    }

    let start = memory as usize;
    flush_instructions(start, start + code.len());
    Some(start)
}

#[cfg(target_arch = "x86_64")]
pub fn jump(target: usize) -> Vec<u8> {
    [&[0xff, 0x25, 0x00, 0x00, 0x00, 0x00][..], &(target as u64).to_le_bytes()].concat()
}

#[cfg(target_arch = "aarch64")]
pub fn jump(target: usize) -> Vec<u8> {
    [&[0x50, 0x00, 0x00, 0x58, 0x00, 0x02, 0x1f, 0xd6][..], &(target as u64).to_le_bytes()].concat()
}

#[cfg(target_arch = "arm")]
pub fn jump(target: usize) -> Vec<u8> {
    [&[0x04, 0xf0, 0x1f, 0xe5][..], &(target as u32).to_le_bytes()].concat()
}

#[cfg(target_arch = "x86")]
pub fn jump(target: usize) -> Vec<u8> {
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
        log::error(&format!("a code page could not be made writable for a patch: {}", io::Error::last_os_error()));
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
