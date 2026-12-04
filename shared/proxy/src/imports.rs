use std::{
    ffi::{CStr, c_void},
    slice,
};

use super::slots;

const PT_DYNAMIC: u32 = 2;
#[cfg(target_pointer_width = "64")]
type Tag = i64;
#[cfg(target_pointer_width = "32")]
type Tag = i32;
const DT_PLTRELSZ: Tag = 2;
const DT_STRTAB: Tag = 5;
const DT_SYMTAB: Tag = 6;
const DT_JMPREL: Tag = 23;
#[cfg(target_arch = "x86_64")]
const SLOTS: [u32; 2] = [6, 7];
#[cfg(target_arch = "aarch64")]
const SLOTS: [u32; 2] = [1025, 1026];
#[cfg(target_arch = "arm")]
const SLOTS: [u32; 2] = [21, 22];
#[cfg(target_arch = "x86")]
const SLOTS: [u32; 2] = [6, 7];
#[cfg(target_pointer_width = "64")]
const DT_REL_TABLE: Tag = 7;
#[cfg(target_pointer_width = "64")]
const DT_REL_SIZE: Tag = 8;
#[cfg(target_pointer_width = "32")]
const DT_REL_TABLE: Tag = 17;
#[cfg(target_pointer_width = "32")]
const DT_REL_SIZE: Tag = 18;

#[cfg(target_pointer_width = "64")]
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

#[cfg(target_pointer_width = "64")]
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

#[cfg(target_pointer_width = "64")]
#[repr(C)]
struct Dynamic {
    tag: Tag,
    value: u64,
}

#[cfg(target_pointer_width = "64")]
#[repr(C)]
struct Relocation {
    offset: u64,
    info: u64,
    addend: i64,
}

#[cfg(target_pointer_width = "64")]
#[repr(C)]
struct Symbol {
    name: u32,
    info: u8,
    other: u8,
    section: u16,
    value: u64,
    size: u64,
}

#[cfg(target_pointer_width = "32")]
#[repr(C)]
struct Header {
    ident: [u8; 16],
    kind: u16,
    machine: u16,
    version: u32,
    entry: u32,
    phoff: u32,
    shoff: u32,
    flags: u32,
    ehsize: u16,
    phentsize: u16,
    phnum: u16,
    shentsize: u16,
    shnum: u16,
    shstrndx: u16,
}

#[cfg(target_pointer_width = "32")]
#[repr(C)]
struct Program {
    kind: u32,
    offset: u32,
    vaddr: u32,
    paddr: u32,
    filesz: u32,
    memsz: u32,
    flags: u32,
    align: u32,
}

#[cfg(target_pointer_width = "32")]
#[repr(C)]
struct Dynamic {
    tag: Tag,
    value: u32,
}

#[cfg(target_pointer_width = "32")]
#[repr(C)]
struct Relocation {
    offset: u32,
    info: u32,
}

#[cfg(target_pointer_width = "32")]
#[repr(C)]
struct Symbol {
    name: u32,
    value: u32,
    size: u32,
    info: u8,
    other: u8,
    section: u16,
}

impl Relocation {
    fn kind(&self) -> u32 {
        #[cfg(target_pointer_width = "64")]
        {
            (self.info & 0xffff_ffff) as u32
        }
        #[cfg(target_pointer_width = "32")]
        {
            self.info & 0xff
        }
    }

    fn symbol(&self) -> usize {
        #[cfg(target_pointer_width = "64")]
        {
            (self.info >> 32) as usize
        }
        #[cfg(target_pointer_width = "32")]
        {
            (self.info >> 8) as usize
        }
    }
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
    let absolute = |value: usize| if value < base { base + value } else { value };
    let find = |tag: Tag| entries.iter().take_while(|entry| entry.tag != 0).find(|entry| entry.tag == tag).map(|entry| entry.value as usize);

    let symbols = absolute(find(DT_SYMTAB)?) as *const Symbol;
    let strings = absolute(find(DT_STRTAB)?) as *const u8;
    let mut relocations = Vec::new();

    for (table, size) in [(DT_JMPREL, DT_PLTRELSZ), (DT_REL_TABLE, DT_REL_SIZE)] {
        if let (Some(start), Some(bytes)) = (find(table), find(size)) {
            relocations.push(unsafe { slice::from_raw_parts(absolute(start) as *const Relocation, bytes / size_of::<Relocation>()) });
        }
    }

    Some(Tables { symbols, strings, relocations })
}

pub fn redirect(base: usize, name: &str, to: usize) -> usize {
    let Some(tables) = tables(base) else {
        return 0;
    };

    let mut patched = 0;
    for relocation in tables.relocations.iter().flat_map(|table| table.iter()) {
        if !SLOTS.contains(&relocation.kind()) {
            continue;
        }

        let symbol = unsafe { &*tables.symbols.add(relocation.symbol()) };
        let found = unsafe { CStr::from_ptr(tables.strings.add(symbol.name as usize).cast()) };
        if found.to_bytes() != name.as_bytes() {
            continue;
        }

        if slots::write((base + relocation.offset as usize) as *mut *const c_void, to as *const c_void) {
            patched += 1;
        }
    }

    patched
}
