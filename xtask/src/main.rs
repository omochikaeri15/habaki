use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, exit},
};

use structured_zstd::encoding::{CompressionLevel, StreamingEncoder};

const API: u32 = 24;
const PATCHES: &str = "patches";
const OUTPUT: &str = "compiled";
const INSTALLED_AS: &str = "libnative-lib.so";
const ORIGINAL: &str = "libponos-lib.so";
const PAGE_SIZE: u64 = 0x4000;
const NOTE_OWNER: &[u8] = b"Habaki\0";
const NOTE_KIND: u32 = 1;
const EXTENSION: &str = "bcx";
const INSTRUCTIONS: &str = "instructions";
const PACK_LEVEL: i32 = 19;
const FILE_MODE: u32 = 0o644;
const PACK_PACKAGE: &str = "pack";

const PT_LOAD: u32 = 1;
const PT_DYNAMIC: u32 = 2;
const PT_NOTE: u32 = 4;
const DT_NULL: u64 = 0;
const DT_NEEDED: u64 = 1;
const DT_STRTAB: u64 = 5;
const DT_SONAME: u64 = 14;

struct Target {
    triple: &'static str,
    linker: &'static str,
    abi: &'static str,
    machine: u16,
    wide: bool,
}

const TARGETS: [Target; 4] = [
    Target { triple: "aarch64-linux-android", linker: "aarch64-linux-android", abi: "arm64-v8a", machine: 183, wide: true },
    Target { triple: "x86_64-linux-android", linker: "x86_64-linux-android", abi: "x86_64", machine: 62, wide: true },
    Target { triple: "armv7-linux-androideabi", linker: "armv7a-linux-androideabi", abi: "armeabi-v7a", machine: 40, wide: false },
    Target { triple: "i686-linux-android", linker: "i686-linux-android", abi: "x86", machine: 3, wide: false },
];

struct Workspace {
    root: PathBuf,
    target_dir: PathBuf,
    bin: PathBuf,
    patches: Vec<(String, PathBuf)>,
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    match args.first().map(String::as_str) {
        Some("compile") => compile(&args[1..]),
        Some("pack") => pack(&args[1..]),
        _ => {
            eprintln!("Use 'cargo compile [patch...]' or 'cargo pack <patch...> [--name <file>]'.");
            exit(2);
        }
    }
}

fn fail(text: &str) -> ! {
    eprintln!("Error: {text}");
    exit(1);
}

fn workspace(wanted: &[String]) -> Workspace {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask sits inside the workspace").to_path_buf();
    let target_dir = env::current_exe()
        .ok()
        .and_then(|exe| Some(exe.parent()?.parent()?.to_path_buf()))
        .unwrap_or_else(|| fail("could not find the target directory"));
    let bin = toolchain();
    let patches = patches(&root);

    if let Some(unknown) = wanted.iter().find(|name| !patches.iter().any(|(patch, _)| patch == *name)) {
        fail(&format!("there is no patch named '{unknown}' in {PATCHES}/"));
    }

    println!("> Linking with the NDK toolchain at {}", bin.display());

    Workspace { root, target_dir, bin, patches }
}

fn compile(wanted: &[String]) {
    let workspace = workspace(wanted);

    for member in workspace.patches.iter().filter(|(name, _)| wanted.is_empty() || wanted.contains(name)) {
        let (patch, _) = member;

        for (target, bytes, note) in link(&workspace, &[member], patch) {
            let folder = workspace.root.join(OUTPUT).join(patch);
            let out = folder.join(format!("{}.so", target.abi));
            fs::create_dir_all(&folder).expect("Failed to create the output folder");
            fs::write(&out, &bytes).expect("Failed to write the patch library");

            println!("> {}", out.display());
            for line in note.lines() {
                println!("    {line}");
            }
        }
    }
}

fn pack(args: &[String]) {
    let (wanted, name) = pack_arguments(args);

    if wanted.is_empty() {
        fail("name the patches to pack, e.g. 'cargo pack offline'");
    }

    if let Some(twice) = wanted.iter().enumerate().find_map(|(i, name)| wanted[..i].contains(name).then_some(name)) {
        fail(&format!("'{twice}' is named twice"));
    }

    let workspace = workspace(&wanted);
    let members: Vec<&(String, PathBuf)> = wanted.iter().filter_map(|name| workspace.patches.iter().find(|(patch, _)| patch == name)).collect();
    let label = wanted.join("+");
    let file = name.unwrap_or_else(|| match wanted.len() {
        1 => wanted[0].clone(),
        count => format!("{}+{}", wanted[0], count - 1),
    });
    let libraries = link(&workspace, &members, &label);

    let instructions = instructions(&libraries).unwrap_or_else(|problem| fail(&format!("{label}: {problem}")));
    let mut entries: Vec<(String, &[u8])> = vec![(INSTRUCTIONS.to_string(), instructions.as_bytes())];
    entries.extend(libraries.iter().map(|(target, bytes, _)| (format!("{}.so", target.abi), bytes.as_slice())));

    let out = workspace.root.join(OUTPUT).join(format!("{file}.{EXTENSION}"));
    fs::create_dir_all(workspace.root.join(OUTPUT)).expect("Failed to create the output folder");
    fs::write(&out, bundle(&entries)).expect("Failed to write the patch file");

    println!("> {}", out.display());
    for line in instructions.lines() {
        println!("    {line}");
    }
}

fn pack_arguments(args: &[String]) -> (Vec<String>, Option<String>) {
    let mut wanted = Vec::new();
    let mut name = None;
    let mut rest = args.iter();

    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--name" => {
                let Some(value) = rest.next() else {
                    fail("'--name' needs a file name, e.g. 'cargo pack offline unsealed --name offline-full'");
                };
                let value = value.strip_suffix(&format!(".{EXTENSION}")).unwrap_or(value);
                if value.is_empty() || value.contains(['/', '\\']) || value.starts_with('.') {
                    fail(&format!("'{value}' cannot be a file name in {OUTPUT}/"));
                }
                if name.replace(value.to_string()).is_some() {
                    fail("'--name' is given twice");
                }
            }
            flag if flag.starts_with("--") => fail(&format!("'{flag}' is not an option of 'cargo pack'; the only one is '--name'")),
            patch => wanted.push(patch.to_string()),
        }
    }

    (wanted, name)
}

fn link(workspace: &Workspace, members: &[&(String, PathBuf)], label: &str) -> Vec<(&'static Target, Vec<u8>, String)> {
    let dir = generate(workspace, members, label);

    TARGETS
        .iter()
        .map(|target| {
            println!("> Building {label} for {}...", target.abi);

            let path = cargo(workspace, target, &dir).join(format!("lib{PACK_PACKAGE}.so"));
            let bytes = fs::read(&path).unwrap_or_else(|err| fail(&format!("could not read {}: {err}", path.display())));
            let note = verify(&bytes, target).unwrap_or_else(|problem| fail(&format!("{label} for {} is not a patch library: {problem}", target.abi)));

            (target, bytes, note)
        })
        .collect()
}

fn cargo(workspace: &Workspace, target: &Target, dir: &Path) -> PathBuf {
    let linker = workspace.bin.join(format!("{}{API}-clang", target.linker));
    let variable = format!("CARGO_TARGET_{}_LINKER", target.triple.to_uppercase().replace('-', "_"));
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());

    let status = Command::new(cargo)
        .args(["build", "--release", "--target", target.triple])
        .env(variable, &linker)
        .env("CARGO_TARGET_DIR", &workspace.target_dir)
        .current_dir(dir)
        .status()
        .expect("Failed to execute cargo");

    if !status.success() {
        fail(&format!("building for {} failed", target.abi));
    }

    workspace.target_dir.join(target.triple).join("release")
}

fn generate(workspace: &Workspace, members: &[&(String, PathBuf)], label: &str) -> PathBuf {
    let dir = workspace.target_dir.join(PACK_PACKAGE).join(label);
    let manifest = fs::read_to_string(workspace.root.join("Cargo.toml")).expect("Failed to read the workspace manifest");
    let profile: String = manifest
        .lines()
        .skip_while(|line| line.trim() != "[profile.release]")
        .enumerate()
        .take_while(|(i, line)| *i == 0 || !line.trim_start().starts_with('['))
        .map(|(_, line)| format!("{line}\n"))
        .collect();
    let dependencies: String = members.iter().map(|(name, path)| format!("{name} = {{ path = {path:?} }}\n")).collect();
    let shared = workspace.root.join("shared");

    let files = [
        (
            dir.join("Cargo.toml"),
            format!(
                "[package]\nname = \"{PACK_PACKAGE}\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\ncrate-type = [\"cdylib\"]\n\n[dependencies]\nproxy = {{ path = {:?} }}\n{dependencies}\n[build-dependencies]\nlink = {{ path = {:?} }}\n\n{profile}\n[workspace]\n",
                shared.join("proxy"),
                shared.join("link"),
            ),
        ),
        (dir.join("build.rs"), "fn main() {\n    link::patch();\n}\n".to_string()),
        (dir.join("src").join("lib.rs"), format!("proxy::pack!({});\n", members.iter().map(|(name, _)| name.replace('-', "_")).collect::<Vec<_>>().join(", "))),
        (dir.join("Cargo.lock"), fs::read_to_string(workspace.root.join("Cargo.lock")).expect("Failed to read the workspace lock file")),
    ];

    for (path, content) in files {
        if fs::read_to_string(&path).is_ok_and(|old| old == content) {
            continue;
        }
        fs::create_dir_all(path.parent().expect("a generated file sits in a folder")).expect("Failed to create the pack crate's folder");
        fs::write(&path, content).expect("Failed to write the pack crate");
    }

    dir
}

fn instructions(libraries: &[(&Target, Vec<u8>, String)]) -> Result<String, String> {
    let split = |note: &str| -> (Vec<String>, Vec<String>) { note.lines().map(str::to_string).partition(|line| !line.starts_with("build ")) };
    let (shared, _) = libraries.first().map(|(_, _, note)| split(note)).ok_or("there are no libraries")?;
    let mut builds: Vec<String> = Vec::new();

    for (target, _, note) in libraries {
        let (lines, own) = split(note);

        if lines != shared {
            return Err(format!("the {} library's note does not match the others outside its build lines", target.abi));
        }

        if let Some(twice) = own.iter().find(|line| builds.contains(line)) {
            return Err(format!("'{twice}' appears in two libraries"));
        }

        builds.extend(own);
    }

    Ok(shared.into_iter().chain(builds).map(|line| line + "\n").collect())
}

fn bundle(entries: &[(String, &[u8])]) -> Vec<u8> {
    let mut builder = tar::Builder::new(Vec::new());
    builder.mode(tar::HeaderMode::Deterministic);

    for (name, data) in entries {
        let mut header = tar::Header::new_gnu();
        header.set_size(data.len() as u64);
        header.set_mode(FILE_MODE);
        header.set_mtime(0);
        header.set_cksum();
        builder.append_data(&mut header, name, *data).expect("Failed to add a file to the patch file");
    }

    let archive = builder.into_inner().expect("Failed to finish the patch file's archive");
    let mut encoder = StreamingEncoder::new(Vec::new(), CompressionLevel::from_level(PACK_LEVEL));
    encoder.set_pledged_content_size(archive.len() as u64).expect("Failed to start compressing the patch file");
    encoder.write_all(&archive).expect("Failed to compress the patch file");
    encoder.finish().expect("Failed to finish compressing the patch file")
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

fn patches(root: &Path) -> Vec<(String, PathBuf)> {
    let mut names: Vec<(String, PathBuf)> = fs::read_dir(root.join(PATCHES))
        .unwrap_or_else(|err| fail(&format!("could not read {PATCHES}/: {err}")))
        .flatten()
        .filter_map(|entry| Some((fs::read_to_string(entry.path().join("Cargo.toml")).ok()?, entry.path())))
        .filter_map(|(manifest, path)| {
            manifest
                .lines()
                .map(str::trim)
                .find_map(|line| line.strip_prefix("name")?.trim_start().strip_prefix('=')?.trim().strip_prefix('"')?.strip_suffix('"').map(str::to_string))
                .map(|name| (name, path))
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

    let class = if target.wide { 2 } else { 1 };
    if bytes.get(..4) != Some(b"\x7fELF".as_slice()) || bytes.get(4) != Some(&class) {
        return Err(format!("not a {}-bit ELF file", if target.wide { 64 } else { 32 }));
    }

    let machine = elf.u16(18);
    if machine != target.machine {
        return Err(format!("e_machine is {machine}, expected {}", target.machine));
    }

    let (phoff, phentsize, phnum) = if target.wide {
        (elf.u64(32) as usize, usize::from(elf.u16(54)), usize::from(elf.u16(56)))
    } else {
        (elf.u32(28) as usize, usize::from(elf.u16(42)), usize::from(elf.u16(44)))
    };
    let segments: Vec<Segment> = (0..phnum)
        .map(|i| phoff + i * phentsize)
        .map(|at| {
            if target.wide {
                Segment { kind: elf.u32(at), offset: elf.u64(at + 8), vaddr: elf.u64(at + 16), filesz: elf.u64(at + 32), align: elf.u64(at + 48) }
            } else {
                Segment { kind: elf.u32(at), offset: u64::from(elf.u32(at + 4)), vaddr: u64::from(elf.u32(at + 8)), filesz: u64::from(elf.u32(at + 16)), align: u64::from(elf.u32(at + 28)) }
            }
        })
        .collect();

    if let Some(load) = segments.iter().find(|segment| segment.kind == PT_LOAD && segment.align < PAGE_SIZE) {
        return Err(format!("a PT_LOAD is aligned to {:#x}, not {PAGE_SIZE:#x}", load.align));
    }

    let dynamic = segments.iter().find(|segment| segment.kind == PT_DYNAMIC).ok_or("there is no PT_DYNAMIC")?;
    let entry = if target.wide { 16 } else { 8 };
    let entries: Vec<(u64, u64)> = (0..dynamic.filesz as usize / entry)
        .map(|i| dynamic.offset as usize + i * entry)
        .map(|at| if target.wide { (elf.u64(at), elf.u64(at + 8)) } else { (u64::from(elf.u32(at)), u64::from(elf.u32(at + 4))) })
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

    if let Some(level) = note.lines().find_map(|line| line.strip_prefix("sdk minimum ")?.parse::<u32>().ok()).filter(|&level| level < API) {
        return Err(format!("the note says 'sdk minimum {level}', but the library is linked for API {API}"));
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
