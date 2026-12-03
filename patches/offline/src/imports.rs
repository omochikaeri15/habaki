use std::{
    ffi::{CStr, c_void},
    slice,
};

use super::table;

const PT_DYNAMIC: u32 = 2;
const DT_PLTRELSZ: i64 = 2;
const DT_STRTAB: i64 = 5;
const DT_SYMTAB: i64 = 6;
const DT_RELA: i64 = 7;
const DT_RELASZ: i64 = 8;
const DT_JMPREL: i64 = 23;
#[cfg(target_arch = "x86_64")]
const SLOTS: [u32; 2] = [6, 7];
#[cfg(target_arch = "aarch64")]
const SLOTS: [u32; 2] = [1025, 1026];

#[repr(C)]
struct Header {
    ident: [u8; 16],
    kind: u16,
    machine: u16,
    version: u32,
    entry: u64,
    phoff: u64,
    shoff: u64,
    flags: u32,
    ehsize: u16,
    phentsize: u16,
    phnum: u16,
    shentsize: u16,
    shnum: u16,
    shstrndx: u16,
}

#[repr(C)]
struct Program {
    kind: u32,
    flags: u32,
    offset: u64,
    vaddr: u64,
    paddr: u64,
    filesz: u64,
    memsz: u64,
    align: u64,
}

#[repr(C)]
struct Dynamic {
    tag: i64,
    value: u64,
}

#[repr(C)]
struct Relocation {
    offset: u64,
    info: u64,
    addend: i64,
}

#[repr(C)]
struct Symbol {
    name: u32,
    info: u8,
    other: u8,
    section: u16,
    value: u64,
    size: u64,
}

struct Tables {
    symbols: *const Symbol,
    strings: *const u8,
    relocations: Vec<&'static [Relocation]>,
}

fn tables(base: usize) -> Option<Tables> {
    let header = unsafe { &*(base as *const Header) };
    if &header.ident[..4] != b"\x7fELF" || header.phentsize as usize != size_of::<Program>() {
        return None;
    }

    let programs = unsafe { slice::from_raw_parts((base + header.phoff as usize) as *const Program, header.phnum as usize) };
    let dynamic = programs.iter().find(|program| program.kind == PT_DYNAMIC)?;
    let entries = unsafe { slice::from_raw_parts((base + dynamic.vaddr as usize) as *const Dynamic, dynamic.memsz as usize / size_of::<Dynamic>()) };
    let absolute = |value: u64| if (value as usize) < base { base + value as usize } else { value as usize };
    let find = |tag: i64| entries.iter().take_while(|entry| entry.tag != 0).find(|entry| entry.tag == tag).map(|entry| entry.value);

    let symbols = absolute(find(DT_SYMTAB)?) as *const Symbol;
    let strings = absolute(find(DT_STRTAB)?) as *const u8;
    let mut relocations = Vec::new();

    for (table, size) in [(DT_JMPREL, DT_PLTRELSZ), (DT_RELA, DT_RELASZ)] {
        if let (Some(start), Some(bytes)) = (find(table), find(size)) {
            relocations.push(unsafe { slice::from_raw_parts(absolute(start) as *const Relocation, bytes as usize / size_of::<Relocation>()) });
        }
    }

    Some(Tables { symbols, strings, relocations })
}

pub(crate) fn redirect(base: usize, name: &str, to: *const c_void) -> usize {
    let Some(tables) = tables(base) else {
        return 0;
    };

    let mut patched = 0;
    for relocation in tables.relocations.iter().flat_map(|table| table.iter()) {
        let kind = (relocation.info & 0xffff_ffff) as u32;
        if !SLOTS.contains(&kind) {
            continue;
        }

        let symbol = unsafe { &*tables.symbols.add((relocation.info >> 32) as usize) };
        let found = unsafe { CStr::from_ptr(tables.strings.add(symbol.name as usize).cast()) };
        if found.to_bytes() != name.as_bytes() {
            continue;
        }

        if table::write((base + relocation.offset as usize) as *mut *const c_void, to) {
            patched += 1;
        }
    }

    patched
}
