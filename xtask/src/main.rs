use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, exit},
};

const API: u32 = 29;
const PATCHES: &str = "patches";
const OUTPUT: &str = "compiled";
const INSTALLED_AS: &str = "libnative-lib.so";
const ORIGINAL: &str = "libponos-lib.so";
const PAGE_SIZE: u64 = 0x4000;
const NOTE_OWNER: &[u8] = b"Habaki\0";
const NOTE_KIND: u32 = 1;

const PT_LOAD: u32 = 1;
const PT_DYNAMIC: u32 = 2;
const PT_NOTE: u32 = 4;
const DT_NULL: u64 = 0;
const DT_NEEDED: u64 = 1;
const DT_STRTAB: u64 = 5;
const DT_SONAME: u64 = 14;

struct Target {
    triple: &'static str,
    abi: &'static str,
    machine: u16,
}

const TARGETS: [Target; 2] = [
    Target { triple: "aarch64-linux-android", abi: "arm64-v8a", machine: 183 },
    Target { triple: "x86_64-linux-android", abi: "x86_64", machine: 62 },
];

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    match args.first().map(String::as_str) {
        Some("compile") => compile(&args[1..]),
        _ => {
            eprintln!("Use 'cargo compile [patch...]'.");
            exit(2);
        }
    }
}

fn fail(text: &str) -> ! {
    eprintln!("Error: {text}");
    exit(1);
}

fn compile(wanted: &[String]) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask sits inside the workspace");
    let target_dir = env::current_exe()
        .ok()
        .and_then(|exe| Some(exe.parent()?.parent()?.to_path_buf()))
        .unwrap_or_else(|| fail("could not find the target directory"));
    let bin = toolchain();
    let patches = patches(root);

    if let Some(unknown) = wanted.iter().find(|name| !patches.contains(name)) {
        fail(&format!("there is no patch named '{unknown}' in {PATCHES}/"));
    }

    println!("> Linking with the NDK toolchain at {}", bin.display());

    for patch in patches.iter().filter(|name| wanted.is_empty() || wanted.contains(name)) {
        for target in &TARGETS {
            build(root, &target_dir, &bin, patch, target);
        }
    }
}

fn build(root: &Path, target_dir: &Path, bin: &Path, patch: &str, target: &Target) {
    let linker = bin.join(format!("{}{API}-clang", target.triple));
    let variable = format!("CARGO_TARGET_{}_LINKER", target.triple.to_uppercase().replace('-', "_"));
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());

    println!("> Building {patch} for {}...", target.abi);

    let status = Command::new(cargo)
        .args(["build", "--release", "-p", patch, "--target", target.triple])
        .env(variable, &linker)
        .env("CARGO_TARGET_DIR", target_dir)
        .current_dir(root)
        .status()
        .expect("Failed to execute cargo");

    if !status.success() {
        fail(&format!("building {patch} for {} failed", target.abi));
    }

    let built = target_dir.join(target.triple).join("release").join(format!("lib{}.so", patch.replace('-', "_")));
    let bytes = fs::read(&built).unwrap_or_else(|err| fail(&format!("could not read {}: {err}", built.display())));
    let note = verify(&bytes, target).unwrap_or_else(|problem| fail(&format!("{patch} for {} is not a patch library: {problem}", target.abi)));

    let folder = root.join(OUTPUT).join(patch);
    let out = folder.join(format!("{}.so", target.abi));
    fs::create_dir_all(&folder).expect("Failed to create the output folder");
    fs::write(&out, &bytes).expect("Failed to write the patch library");

    println!("> {}", out.display());
    for line in note.lines() {
        println!("    {line}");
    }
}

fn toolchain() -> PathBuf {
    let prebuilt = ndk().join("toolchains/llvm/prebuilt");

    fs::read_dir(&prebuilt)
        .ok()
        .and_then(|mut entries| entries.find_map(Result::ok))
        .map(|host| host.path().join("bin"))
        .unwrap_or_else(|| fail(&format!("the NDK has no prebuilt toolchain in {}", prebuilt.display())))
}

fn ndk() -> PathBuf {
    let set = env::var_os("ANDROID_NDK_ROOT").or_else(|| env::var_os("ANDROID_NDK_HOME")).map(PathBuf::from);

    set.or_else(|| {
        let sdk = env::var_os("ANDROID_HOME")
            .or_else(|| env::var_os("ANDROID_SDK_ROOT"))
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| Path::new(&home).join("Android/Sdk")))?;

        fs::read_dir(sdk.join("ndk")).ok()?.flatten().map(|entry| entry.path()).max_by_key(|path| version_key(path))
    })
    .unwrap_or_else(|| fail("no Android NDK was found: set ANDROID_NDK_ROOT or install one under the SDK's ndk folder"))
}

fn version_key(path: &Path) -> Vec<u64> {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(|name| name.split('.').filter_map(|part| part.parse().ok()).collect())
        .unwrap_or_default()
}

fn patches(root: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(root.join(PATCHES))
        .unwrap_or_else(|err| fail(&format!("could not read {PATCHES}/: {err}")))
        .flatten()
        .filter_map(|entry| fs::read_to_string(entry.path().join("Cargo.toml")).ok())
        .filter_map(|manifest| {
            manifest
                .lines()
                .map(str::trim)
                .find_map(|line| line.strip_prefix("name")?.trim_start().strip_prefix('=')?.trim().strip_prefix('"')?.strip_suffix('"').map(str::to_string))
        })
        .collect();

    names.sort();
    names
}

#[derive(Clone, Copy)]
struct Elf<'a>(&'a [u8]);

impl Elf<'_> {
    fn u16(&self, at: usize) -> u16 {
        u16::from_le_bytes(self.0[at..at + 2].try_into().unwrap())
    }

    fn u32(&self, at: usize) -> u32 {
        u32::from_le_bytes(self.0[at..at + 4].try_into().unwrap())
    }

    fn u64(&self, at: usize) -> u64 {
        u64::from_le_bytes(self.0[at..at + 8].try_into().unwrap())
    }

    fn text(&self, at: usize) -> String {
        let end = self.0[at..].iter().position(|&byte| byte == 0).map_or(self.0.len(), |len| at + len);
        String::from_utf8_lossy(&self.0[at..end]).into_owned()
    }
}

struct Segment {
    kind: u32,
    offset: u64,
    vaddr: u64,
    filesz: u64,
    align: u64,
}

fn verify(bytes: &[u8], target: &Target) -> Result<String, String> {
    let elf = Elf(bytes);

    if bytes.get(..5) != Some(b"\x7fELF\x02".as_slice()) {
        return Err("not a 64-bit ELF file".into());
    }

    let machine = elf.u16(18);
    if machine != target.machine {
        return Err(format!("e_machine is {machine}, expected {}", target.machine));
    }

    let (phoff, phentsize, phnum) = (elf.u64(32) as usize, usize::from(elf.u16(54)), usize::from(elf.u16(56)));
    let segments: Vec<Segment> = (0..phnum)
        .map(|i| phoff + i * phentsize)
        .map(|at| Segment { kind: elf.u32(at), offset: elf.u64(at + 8), vaddr: elf.u64(at + 16), filesz: elf.u64(at + 32), align: elf.u64(at + 48) })
        .collect();

    if let Some(load) = segments.iter().find(|segment| segment.kind == PT_LOAD && segment.align < PAGE_SIZE) {
        return Err(format!("a PT_LOAD is aligned to {:#x}, not {PAGE_SIZE:#x}", load.align));
    }

    let dynamic = segments.iter().find(|segment| segment.kind == PT_DYNAMIC).ok_or("there is no PT_DYNAMIC")?;
    let entries: Vec<(u64, u64)> = (0..dynamic.filesz as usize / 16)
        .map(|i| dynamic.offset as usize + i * 16)
        .map(|at| (elf.u64(at), elf.u64(at + 8)))
        .take_while(|&(tag, _)| tag != DT_NULL)
        .collect();

    let strtab = entries.iter().find(|&&(tag, _)| tag == DT_STRTAB).map(|&(_, vaddr)| vaddr).ok_or("there is no DT_STRTAB")?;
    let strtab = segments
        .iter()
        .find(|segment| segment.kind == PT_LOAD && (segment.vaddr..segment.vaddr + segment.filesz).contains(&strtab))
        .map(|segment| (strtab - segment.vaddr + segment.offset) as usize)
        .ok_or("DT_STRTAB is outside every PT_LOAD")?;
    let names = |wanted: u64| entries.iter().filter(move |&&(tag, _)| tag == wanted).map(move |&(_, at)| elf.text(strtab + at as usize));

    if !names(DT_NEEDED).any(|name| name == ORIGINAL) {
        return Err(format!("DT_NEEDED does not include {ORIGINAL}"));
    }

    if !names(DT_SONAME).any(|name| name == INSTALLED_AS) {
        return Err(format!("DT_SONAME is not {INSTALLED_AS}"));
    }

    let note = segments
        .iter()
        .filter(|segment| segment.kind == PT_NOTE)
        .find_map(|segment| habaki_note(&bytes[segment.offset as usize..(segment.offset + segment.filesz) as usize]))
        .ok_or("there is no Habaki note in a PT_NOTE segment")?;

    if !note.starts_with("format 1\n") {
        return Err("the Habaki note does not start with 'format 1'".into());
    }

    Ok(note)
}

fn habaki_note(notes: &[u8]) -> Option<String> {
    let elf = Elf(notes);
    let mut at = 0;

    while at + 12 <= notes.len() {
        let (name_len, desc_len, kind) = (elf.u32(at) as usize, elf.u32(at + 4) as usize, elf.u32(at + 8));
        let name = at + 12;
        let desc = name + name_len.next_multiple_of(4);

        if kind == NOTE_KIND && notes.get(name..name + name_len) == Some(NOTE_OWNER) {
            let text = notes.get(desc..desc + desc_len)?;
            return Some(String::from_utf8_lossy(text).trim_end_matches('\0').to_string());
        }

        at = desc + desc_len.next_multiple_of(4);
    }

    None
}
