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
    while i < patch.permissions.len() {
        let permission = patch.permissions[i];
        at = put(out, at, b"permission ");
        at = put(out, at, permission.action().as_bytes());
        at = put(out, at, b" ");
        at = put(out, at, permission.name().as_bytes());
        at = put(out, at, b"\n");
        i += 1;
    }

    if patch.downloads {
        at = put(out, at, b"bundle downloads\n");
    }

    i = 0;
    while i < patch.files.len() {
        let file = &patch.files[i];
        at = put(out, at, b"file ");
        at = put_word(out, at, file.name.as_bytes());
        at = put(out, at, b" ");
        at = put_base64(out, at, file.content);
        at = put(out, at, b"\n");
        i += 1;
    }

    i = 0;
    while i < patch.edits.len() {
        let edit = &patch.edits[i];
        at = put(out, at, b"edit ");
        at = put_word(out, at, edit.file.as_bytes());
        at = put(out, at, b" ");
        at = put_word(out, at, edit.key.as_bytes());
        at = put(out, at, b" ");
        at = put_number(out, at, edit.column);
        at = put(out, at, b" ");
        at = put_word(out, at, edit.value.as_bytes());
        at = put(out, at, b"\n");
        i += 1;
    }

    i = 0;
    while i < patch.assets.len() {
        at = put(out, at, b"asset ");
        at = put_word(out, at, patch.assets[i].as_bytes());
        at = put(out, at, b"\n");
        i += 1;
    }

    i = 0;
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
    while i < patch.permissions.len() {
        let name = patch.permissions[i].name().as_bytes();
        assert!(is_permission(name), "a permission name is letters, digits, dots and underscores");

        let mut j = 0;
        while j < i {
            assert!(!equal(name, patch.permissions[j].name().as_bytes()), "a permission is listed twice");
            j += 1;
        }
        i += 1;
    }

    i = 0;
    while i < patch.files.len() {
        assert!(is_word(patch.files[i].name.as_bytes()), "a file name is one word");
        assert!(!patch.files[i].content.is_empty(), "a file has content");
        i += 1;
    }

    i = 0;
    while i < patch.edits.len() {
        let edit = &patch.edits[i];
        assert!(is_word(edit.file.as_bytes()), "an edit's file name is one word");
        assert!(!edit.key.is_empty() && !edit.value.is_empty(), "an edit's key and value are not empty");
        i += 1;
    }

    i = 0;
    while i < patch.assets.len() {
        assert!(is_word(patch.assets[i].as_bytes()), "an asset name is one word");
        i += 1;
    }

    i = 0;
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

const fn put_word(out: &mut [u8], mut at: usize, bytes: &[u8]) -> usize {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";

    let mut i = 0;
    while i < bytes.len() {
        let byte = bytes[i];
        at = if byte == b'%' || byte <= b' ' || byte == 0x7f {
            put(out, at, &[b'%', HEX[(byte >> 4) as usize], HEX[(byte & 15) as usize]])
        } else {
            put(out, at, &[byte])
        };
        i += 1;
    }

    at
}

const fn put_base64(out: &mut [u8], mut at: usize, bytes: &[u8]) -> usize {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    let mut i = 0;
    while i < bytes.len() {
        let rest = bytes.len() - i;
        let chunk = (bytes[i] as u32) << 16 | if rest > 1 { (bytes[i + 1] as u32) << 8 } else { 0 } | if rest > 2 { bytes[i + 2] as u32 } else { 0 };
        let quad = [
            ALPHABET[(chunk >> 18) as usize & 63],
            ALPHABET[(chunk >> 12) as usize & 63],
            if rest > 1 { ALPHABET[(chunk >> 6) as usize & 63] } else { b'=' },
            if rest > 2 { ALPHABET[chunk as usize & 63] } else { b'=' },
        ];
        at = put(out, at, &quad);
        i += 3;
    }

    at
}

const fn put_number(out: &mut [u8], at: usize, value: u32) -> usize {
    let mut digits = [0u8; 10];
    let mut len = 0;
    let mut rest = value;

    loop {
        digits[9 - len] = b'0' + (rest % 10) as u8;
        len += 1;
        rest /= 10;
        if rest == 0 {
            break;
        }
    }

    put(out, at, digits.split_at(10 - len).1)
}

const fn is_word(bytes: &[u8]) -> bool {
    if bytes.is_empty() {
        return false;
    }

    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] <= b' ' || bytes[i] == 0x7f {
            return false;
        }
        i += 1;
    }

    true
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

const fn is_permission(bytes: &[u8]) -> bool {
    if bytes.is_empty() {
        return false;
    }

    let mut i = 0;
    while i < bytes.len() {
        if !matches!(bytes[i], b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'_') {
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
    use crate::{Build, Edit, File, Patch, Permission, Region};

    use super::{Note, note, note_len};

    const PATCH: Patch = Patch {
        name: "Offline",
        required: true,
        permissions: &[Permission::Remove("android.permission.INTERNET")],
        downloads: true,
        files: &[File { name: "key.pem", content: b"hello" }],
        edits: &[Edit { file: "Table.tsv", key: "19", column: 2, value: "255" }, Edit { file: "Text.tsv", key: "line", column: 1, value: "two words, 100%" }],
        assets: &["event.tsv"],
        builds: &[Build { id: "0a1b", region: Region::En, version: "15.7.0" }],
    };

    #[test]
    fn note_matches_format_1() {
        const N: usize = note_len(&PATCH);
        let Note(bytes): Note<N> = note(&PATCH);
        // "hello" in base64 is aGVsbG8=, the column is a plain number, spaces and percents in a word are percent-escaped
        let text = b"format 1\nname Offline\nrequired true\npermission remove android.permission.INTERNET\nbundle downloads\nfile key.pem aGVsbG8=\nedit Table.tsv 19 2 255\nedit Text.tsv line 1 two%20words,%20100%25\nasset event.tsv\nbuild 0a1b en 15.7.0\n";

        // Elf_Nhdr, then the owner padded to 8, then the text padded to 4 with NULs
        assert_eq!(bytes[..12], [7, 0, 0, 0, text.len() as u8, 0, 0, 0, 1, 0, 0, 0]);
        assert_eq!(&bytes[12..20], b"Habaki\0\0");
        assert_eq!(&bytes[20..20 + text.len()], text);
        assert!(bytes[20 + text.len()..].iter().all(|&b| b == 0));
        assert_eq!(N, 20 + text.len().next_multiple_of(4));
    }
}
