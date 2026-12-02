use super::Patch;

const OWNER: &[u8] = b"Habaki\0";
const KIND: u32 = 1;
const HEADER: usize = 12;

#[repr(C, align(4))]
pub struct Note<const N: usize>([u8; N]);

pub const fn note_len(patch: &Patch) -> usize {
    HEADER + pad(OWNER.len()) + pad(text(&mut [], 0, patch))
}

pub const fn note<const N: usize>(patch: &Patch) -> Note<N> {
    check(patch);

    let mut out = [0; N];
    let mut at = put(&mut out, 0, &(OWNER.len() as u32).to_le_bytes());
    at = put(&mut out, at, &(text(&mut [], 0, patch) as u32).to_le_bytes());
    at = put(&mut out, at, &KIND.to_le_bytes());
    at = pad(put(&mut out, at, OWNER));
    at = pad(text(&mut out, at, patch));
    assert!(at == N, "the note's buffer does not match note_len");

    Note(out)
}

const fn text(out: &mut [u8], mut at: usize, patch: &Patch) -> usize {
    let required: &[u8] = if patch.required { b"true" } else { b"false" };

    at = put(out, at, b"format 1\nname ");
    at = put(out, at, patch.name.as_bytes());
    at = put(out, at, b"\nrequired ");
    at = put(out, at, required);
    at = put(out, at, b"\n");

    let mut i = 0;
    while i < patch.builds.len() {
        let build = &patch.builds[i];
        at = put(out, at, b"build ");
        at = put(out, at, build.id.as_bytes());
        at = put(out, at, b" ");
        at = put(out, at, build.region.code().as_bytes());
        at = put(out, at, b" ");
        at = put(out, at, build.version.as_bytes());
        at = put(out, at, b"\n");
        i += 1;
    }

    at
}

const fn check(patch: &Patch) {
    assert!(!patch.name.is_empty() && !contains(patch.name.as_bytes(), b'\n'), "a patch name is one non-empty line");
    assert!(!patch.builds.is_empty(), "a patch lists at least one build");

    let mut i = 0;
    while i < patch.builds.len() {
        let build = &patch.builds[i];
        assert!(is_hex(build.id.as_bytes()), "a build ID is lowercase hex of even length");
        assert!(is_version(build.version.as_bytes()), "a version is numbers separated by dots");

        let mut j = 0;
        while j < i {
            assert!(!equal(build.id.as_bytes(), patch.builds[j].id.as_bytes()), "a build ID is listed twice");
            j += 1;
        }
        i += 1;
    }
}

const fn put(out: &mut [u8], at: usize, bytes: &[u8]) -> usize {
    if !out.is_empty() {
        let mut i = 0;
        while i < bytes.len() {
            out[at + i] = bytes[i];
            i += 1;
        }
    }

    at + bytes.len()
}

const fn pad(len: usize) -> usize {
    len.next_multiple_of(4)
}

const fn contains(bytes: &[u8], wanted: u8) -> bool {
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == wanted {
            return true;
        }
        i += 1;
    }

    false
}

const fn equal(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }

    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }

    true
}

const fn is_hex(bytes: &[u8]) -> bool {
    if bytes.is_empty() || !bytes.len().is_multiple_of(2) {
        return false;
    }

    let mut i = 0;
    while i < bytes.len() {
        if !matches!(bytes[i], b'0'..=b'9' | b'a'..=b'f') {
            return false;
        }
        i += 1;
    }

    true
}

const fn is_version(bytes: &[u8]) -> bool {
    if bytes.is_empty() || bytes[0] == b'.' || bytes[bytes.len() - 1] == b'.' {
        return false;
    }

    let mut i = 0;
    while i < bytes.len() {
        if !matches!(bytes[i], b'0'..=b'9' | b'.') {
            return false;
        }
        i += 1;
    }

    true
}

#[cfg(test)]
mod tests {
    use crate::{Build, Patch, Region};

    use super::{Note, note, note_len};

    const PATCH: Patch = Patch { name: "Offline", required: true, builds: &[Build { id: "0a1b", region: Region::En, version: "15.7.0" }] };

    #[test]
    fn note_matches_format_1() {
        const N: usize = note_len(&PATCH);
        let Note(bytes): Note<N> = note(&PATCH);
        let text = b"format 1\nname Offline\nrequired true\nbuild 0a1b en 15.7.0\n";

        // Elf_Nhdr, then the owner padded to 8, then the text padded to 4 with NULs
        assert_eq!(bytes[..12], [7, 0, 0, 0, text.len() as u8, 0, 0, 0, 1, 0, 0, 0]);
        assert_eq!(&bytes[12..20], b"Habaki\0\0");
        assert_eq!(&bytes[20..20 + text.len()], text);
        assert!(bytes[20 + text.len()..].iter().all(|&b| b == 0));
        assert_eq!(N, 20 + text.len().next_multiple_of(4));
    }
}
