use std::{env, fs, path::Path};

const ORIGINAL: &str = "ponos-lib";
const SONAME: &str = "libnative-lib.so";
const PAGE_SIZE: u32 = 0x4000;

const EM_AARCH64: u16 = 183;
const EM_X86_64: u16 = 62;

const SHT_STRTAB: u32 = 3;
const SHT_DYNAMIC: u32 = 6;
const SHT_DYNSYM: u32 = 11;
const SHF_WRITE: u64 = 1;
const SHF_ALLOC: u64 = 2;
const DT_NULL: u64 = 0;
const DT_SONAME: u64 = 14;

const DYNSTR: &[u8] = b"\0libponos-lib.so\0";
const SHSTRTAB: &[u8] = b"\0.dynstr\0.dynsym\0.dynamic\0.shstrtab\0";
const SYM_SIZE: usize = 24;
const DYN_SIZE: usize = 16;
const HEADER_SIZE: usize = 64;
const SECTION_SIZE: usize = 64;

pub fn patch() {
    println!("cargo::rerun-if-changed=build.rs");

    if env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os != "android") {
        return;
    }

    let arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let machine = match arch.as_str() {
        "aarch64" => EM_AARCH64,
        "x86_64" => EM_X86_64,
        _ => {
            println!("cargo::error=patches are built for aarch64 and x86_64 only, not '{arch}'");
            return;
        }
    };

    let Some(out) = env::var_os("OUT_DIR") else {
        println!("cargo::error=OUT_DIR is not set");
        return;
    };
    let out = Path::new(&out);

    if let Err(err) = fs::write(out.join(format!("lib{ORIGINAL}.so")), stub(machine)) {
        println!("cargo::error=could not write the lib{ORIGINAL}.so stub: {err}");
        return;
    }

    println!("cargo::rustc-link-search=native={}", out.display());

    for arg in [
        "-Wl,--no-as-needed".to_string(),
        format!("-l{ORIGINAL}"),
        "-Wl,--as-needed".to_string(),
        format!("-Wl,-soname,{SONAME}"),
        format!("-Wl,-z,max-page-size={PAGE_SIZE}"),
        "-Wl,--build-id=sha1".to_string(),
        "-Wl,-z,defs".to_string(),
    ] {
        println!("cargo::rustc-link-arg-cdylib={arg}");
    }
}

fn stub(machine: u16) -> Vec<u8> {
    let dynstr = HEADER_SIZE;
    let dynsym = align(dynstr + DYNSTR.len());
    let dynamic = dynsym + SYM_SIZE;
    let shstrtab = dynamic + 2 * DYN_SIZE;
    let sections = align(shstrtab + SHSTRTAB.len());

    let mut elf = Vec::with_capacity(sections + 5 * SECTION_SIZE);

    elf.extend_from_slice(&[0x7f, b'E', b'L', b'F', 2, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    put16(&mut elf, 3);
    put16(&mut elf, machine);
    put32(&mut elf, 1);
    put64(&mut elf, 0);
    put64(&mut elf, 0);
    put64(&mut elf, sections as u64);
    put32(&mut elf, 0);
    put16(&mut elf, HEADER_SIZE as u16);
    put16(&mut elf, 0);
    put16(&mut elf, 0);
    put16(&mut elf, SECTION_SIZE as u16);
    put16(&mut elf, 5);
    put16(&mut elf, 4);

    elf.extend_from_slice(DYNSTR);
    elf.resize(dynsym, 0);
    elf.resize(dynsym + SYM_SIZE, 0);
    put64(&mut elf, DT_SONAME);
    put64(&mut elf, 1);
    put64(&mut elf, DT_NULL);
    put64(&mut elf, 0);
    elf.extend_from_slice(SHSTRTAB);
    elf.resize(sections, 0);

    elf.resize(sections + SECTION_SIZE, 0);
    section(&mut elf, Section { name: 1, kind: SHT_STRTAB, flags: SHF_ALLOC, offset: dynstr, size: DYNSTR.len(), link: 0, info: 0, align: 1, entsize: 0 });
    section(&mut elf, Section { name: 9, kind: SHT_DYNSYM, flags: SHF_ALLOC, offset: dynsym, size: SYM_SIZE, link: 1, info: 1, align: 8, entsize: SYM_SIZE });
    section(&mut elf, Section { name: 17, kind: SHT_DYNAMIC, flags: SHF_ALLOC | SHF_WRITE, offset: dynamic, size: 2 * DYN_SIZE, link: 1, info: 0, align: 8, entsize: DYN_SIZE });
    section(&mut elf, Section { name: 26, kind: SHT_STRTAB, flags: 0, offset: shstrtab, size: SHSTRTAB.len(), link: 0, info: 0, align: 1, entsize: 0 });

    elf
}

struct Section {
    name: u32,
    kind: u32,
    flags: u64,
    offset: usize,
    size: usize,
    link: u32,
    info: u32,
    align: u64,
    entsize: usize,
}

fn section(elf: &mut Vec<u8>, header: Section) {
    put32(elf, header.name);
    put32(elf, header.kind);
    put64(elf, header.flags);
    put64(elf, 0);
    put64(elf, header.offset as u64);
    put64(elf, header.size as u64);
    put32(elf, header.link);
    put32(elf, header.info);
    put64(elf, header.align);
    put64(elf, header.entsize as u64);
}

const fn align(at: usize) -> usize {
    at.next_multiple_of(8)
}

fn put16(elf: &mut Vec<u8>, value: u16) {
    elf.extend_from_slice(&value.to_le_bytes());
}

fn put32(elf: &mut Vec<u8>, value: u32) {
    elf.extend_from_slice(&value.to_le_bytes());
}

fn put64(elf: &mut Vec<u8>, value: u64) {
    elf.extend_from_slice(&value.to_le_bytes());
}
