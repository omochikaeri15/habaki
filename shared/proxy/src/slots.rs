use std::{
    ffi::c_void,
    fs::{self, File},
    io,
    os::unix::fs::FileExt,
    str,
};

use libc::{_SC_PAGESIZE, PROT_EXEC, PROT_READ, PROT_WRITE, close, mprotect, pipe, read, sysconf};

use super::log;

const MAPS: &str = "/proc/self/maps";
const MEMORY: &str = "/proc/self/mem";
const ATTEMPTS: usize = 3;

#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub fn write(slot: *mut *const c_void, value: *const c_void) -> bool {
    place(slot, value).inspect_err(|text| log::error(text)).is_ok()
}

fn place(slot: *mut *const c_void, value: *const c_void) -> Result<(), String> {
    let page = usize::try_from(unsafe { sysconf(_SC_PAGESIZE) }).map_err(|_| String::from("the page size could not be read for a table write"))?;
    let start = (slot as usize & !(page - 1)) as *mut c_void;

    direct(slot, value, start, page).or_else(|refused| {
        forced(slot, value)
            .inspect(|()| log::info(&format!("a function table {refused}, as under an ARM translation layer, so the hook went in through {MEMORY}")))
            .map_err(|err| format!("a function table {refused}, as it does when the game runs through an ARM translation layer, and a write through {MEMORY} failed too ({err})"))
    })
}

fn direct(slot: *mut *const c_void, value: *const c_void, start: *mut c_void, page: usize) -> Result<(), String> {
    let protection = (0..ATTEMPTS).find_map(|_| protection(slot as usize)).ok_or("is in no mapping the memory map lists")?;

    let locked = protection & PROT_WRITE == 0;

    if locked && unsafe { mprotect(start, page, PROT_READ | PROT_WRITE) } != 0 {
        return Err(format!("could not be made writable ({})", io::Error::last_os_error()));
    }

    let placed = writable(slot).map(|()| unsafe { slot.write_volatile(value) });

    if locked && unsafe { mprotect(start, page, protection) } != 0 {
        log::warn("a function table's protection could not be restored");
    }

    placed.map_err(|err| format!("refuses writes ({err})"))
}

fn forced(slot: *mut *const c_void, value: *const c_void) -> io::Result<()> {
    File::options().write(true).open(MEMORY)?.write_all_at(&(value as usize).to_ne_bytes(), slot as usize as u64)?;

    if unsafe { slot.read_volatile() } == value { Ok(()) } else { Err(io::Error::other("the slot kept its old value")) }
}

fn writable(slot: *mut *const c_void) -> io::Result<()> {
    let current = unsafe { slot.read_volatile() } as usize;
    let bytes = current.to_ne_bytes();
    let mut ends = [0; 2];

    if unsafe { pipe(ends.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }

    let [reader, writer] = ends;
    let whole = |moved: isize| usize::try_from(moved) == Ok(bytes.len());
    let probed = whole(unsafe { libc::write(writer, bytes.as_ptr().cast(), bytes.len()) }) && whole(unsafe { read(reader, slot.cast(), bytes.len()) });
    let result = if probed { Ok(()) } else { Err(io::Error::last_os_error()) };

    unsafe { close(reader) };
    unsafe { close(writer) };
    result
}

fn protection(addr: usize) -> Option<i32> {
    let maps = fs::read(MAPS).inspect_err(|err| log::error(&format!("the memory map could not be read: {err}"))).ok()?;

    maps.split(|&byte| byte == b'\n').find_map(|line| {
        let mut fields = line.split(u8::is_ascii_whitespace).filter(|field| !field.is_empty());
        let (start, end) = str::from_utf8(fields.next()?).ok()?.split_once('-')?;
        let range = usize::from_str_radix(start, 16).ok()?..usize::from_str_radix(end, 16).ok()?;
        let flags = fields.next()?;

        range.contains(&addr).then(|| {
            [(b'r', PROT_READ), (b'w', PROT_WRITE), (b'x', PROT_EXEC)]
                .iter()
                .zip(flags)
                .filter(|&(&(wanted, _), &flag)| wanted == flag)
                .fold(0, |all, (&(_, bit), _)| all | bit)
        })
    })
}
