use super::{Language, Patch};

const OWNER: &[u8] = b"Habaki\0";
const KIND: u32 = 1;
const HEADER: usize = 12;
const SEPARATOR: &[u8] = b" + ";
const LOWEST_SDK: u32 = 21;

#[repr(C, align(4))]
pub struct Note<const N: usize>([u8; N]);

pub const fn note_len(patches: &[&Patch]) -> usize {
    HEADER + pad(OWNER.len()) + pad(text(&mut [], 0, patches))
}

pub const fn note<const N: usize>(patches: &[&Patch]) -> Note<N> {
    validate(patches);

    let mut out = [0; N];
    let mut at = put(&mut out, 0, &(OWNER.len() as u32).to_le_bytes());
    at = put(&mut out, at, &(text(&mut [], 0, patches) as u32).to_le_bytes());
    at = put(&mut out, at, &KIND.to_le_bytes());
    at = pad(put(&mut out, at, OWNER));
    at = pad(text(&mut out, at, patches));
    assert!(at == N, "the note's buffer does not match note_len");

    Note(out)
}

const fn text(out: &mut [u8], mut at: usize, patches: &[&Patch]) -> usize {
    let required: &[u8] = if any_required(patches) { b"true" } else { b"false" };

    at = put(out, at, b"format 1\nname ");
    let mut p = 0;
    while p < patches.len() {
        if p > 0 {
            at = put(out, at, SEPARATOR);
        }
        at = put(out, at, patches[p].name.as_bytes());
        p += 1;
    }
    at = put(out, at, b"\nrequired ");
    at = put(out, at, required);
    at = put(out, at, b"\n");

    p = 0;
    while p < patches.len() {
        let mut i = 0;
        while i < patches[p].permissions.len() {
            let permission = patches[p].permissions[i];
            if !earlier_permission(patches, p, permission.name().as_bytes()) {
                at = put(out, at, b"permission ");
                at = put(out, at, permission.action().as_bytes());
                at = put(out, at, b" ");
                at = put(out, at, permission.name().as_bytes());
                at = put(out, at, b"\n");
            }
            i += 1;
        }
        p += 1;
    }

    if any_downloads(patches) {
        at = put(out, at, b"bundle downloads");
        let mut l = 0;
        while l < Language::ALL.len() {
            if any_language(patches, Language::ALL[l]) {
                at = put(out, at, b" ");
                at = put(out, at, Language::ALL[l].code().as_bytes());
            }
            l += 1;
        }
        at = put(out, at, b"\n");
    }

    if any_editable(patches) {
        at = put(out, at, b"packs editable\n");
    }

    if any_cull(patches) {
        at = put(out, at, b"packs cull\n");
    }

    if any_trim(patches) {
        at = put(out, at, b"libraries cull\n");
    }

    p = 0;
    while p < patches.len() {
        let mut i = 0;
        while i < patches[p].files.len() {
            let file = &patches[p].files[i];
            if !earlier_file(patches, p, file.name.as_bytes()) {
                at = put(out, at, b"file ");
                at = put_word(out, at, file.name.as_bytes());
                at = put(out, at, b" ");
                at = put_base64(out, at, file.content);
                at = put(out, at, b"\n");
            }
            i += 1;
        }
        p += 1;
    }

    p = 0;
    while p < patches.len() {
        let mut i = 0;
        while i < patches[p].edits.len() {
            let edit = &patches[p].edits[i];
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
        p += 1;
    }

    p = 0;
    while p < patches.len() {
        let mut i = 0;
        while i < patches[p].assets.len() {
            let asset = patches[p].assets[i].as_bytes();
            if !earlier_asset(patches, p, asset) {
                at = put(out, at, b"asset ");
                at = put_word(out, at, asset);
                at = put(out, at, b"\n");
            }
            i += 1;
        }
        p += 1;
    }

    p = 0;
    while p < patches.len() {
        let mut i = 0;
        while i < patches[p].strings.len() {
            let text = &patches[p].strings[i];
            if !earlier_string(patches, p, text.name.as_bytes()) {
                at = put(out, at, b"string ");
                at = put_word(out, at, text.name.as_bytes());
                at = put(out, at, b" ");
                at = put_word(out, at, text.value.as_bytes());
                at = put(out, at, b"\n");
            }
            i += 1;
        }
        p += 1;
    }

    p = 0;
    while p < patches.len() {
        let mut i = 0;
        while i < patches[p].metas.len() {
            let meta = &patches[p].metas[i];
            if !earlier_meta(patches, p, meta.name.as_bytes()) {
                at = put(out, at, b"meta ");
                at = put_word(out, at, meta.name.as_bytes());
                at = put(out, at, b" ");
                at = put_word(out, at, meta.value.as_bytes());
                at = put(out, at, b"\n");
            }
            i += 1;
        }
        p += 1;
    }

    if let Some(level) = shared_sdk(patches) {
        at = put(out, at, b"sdk minimum ");
        at = put_number(out, at, level);
        at = put(out, at, b"\n");
    }

    let mut i = 0;
    while i < patches[0].builds.len() {
        let build = &patches[0].builds[i];
        if everyone_has(patches, build.id.as_bytes()) {
            at = put(out, at, b"build ");
            at = put(out, at, build.id.as_bytes());
            at = put(out, at, b" ");
            at = put(out, at, build.region.code().as_bytes());
            at = put(out, at, b" ");
            at = put(out, at, build.version.as_bytes());
            at = put(out, at, b"\n");
        }
        i += 1;
    }

    at
}

pub const fn validate(patches: &[&Patch]) {
    assert!(!patches.is_empty(), "a library holds at least one patch");

    let mut p = 0;
    while p < patches.len() {
        check_one(patches[p]);

        let mut q = 0;
        while q < p {
            check_pair(patches[q], patches[p]);
            q += 1;
        }
        p += 1;
    }

    let mut shared = 0;
    let mut i = 0;
    while i < patches[0].builds.len() {
        if everyone_has(patches, patches[0].builds[i].id.as_bytes()) {
            shared += 1;
        }
        i += 1;
    }
    assert!(shared > 0, "the patches share no build on this architecture");
}

const fn check_one(patch: &Patch) {
    assert!(!patch.name.is_empty() && !contains(patch.name.as_bytes(), b'\n'), "a patch name is one non-empty line");
    assert!(!patch.builds.is_empty(), "a patch lists at least one build");

    if let Some(level) = patch.sdk {
        assert!(level >= LOWEST_SDK, "a minimum SDK is an Android API level of 21 or more");
    }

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
    while i < patch.strings.len() {
        let text = &patch.strings[i];
        assert!(is_word(text.name.as_bytes()) && !text.value.is_empty(), "a string is a one-word name and a value");

        let mut j = 0;
        while j < i {
            assert!(!equal(text.name.as_bytes(), patch.strings[j].name.as_bytes()), "a string is set twice");
            j += 1;
        }
        i += 1;
    }

    i = 0;
    while i < patch.metas.len() {
        let meta = &patch.metas[i];
        assert!(is_word(meta.name.as_bytes()) && !meta.value.is_empty(), "a meta is a one-word name and a value");

        let mut j = 0;
        while j < i {
            assert!(!equal(meta.name.as_bytes(), patch.metas[j].name.as_bytes()), "a meta is set twice");
            j += 1;
        }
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

const fn check_pair(first: &Patch, second: &Patch) {
    assert!(!equal(first.name.as_bytes(), second.name.as_bytes()), "a patch is packed twice");

    let mut i = 0;
    while i < first.permissions.len() {
        let mut j = 0;
        while j < second.permissions.len() {
            let (a, b) = (first.permissions[i], second.permissions[j]);
            assert!(!equal(a.name().as_bytes(), b.name().as_bytes()) || equal(a.action().as_bytes(), b.action().as_bytes()), "two patches disagree on a permission");
            j += 1;
        }
        i += 1;
    }

    i = 0;
    while i < first.files.len() {
        let mut j = 0;
        while j < second.files.len() {
            let (a, b) = (&first.files[i], &second.files[j]);
            assert!(!equal(a.name.as_bytes(), b.name.as_bytes()) || equal(a.content, b.content), "two patches place different files under one name");
            j += 1;
        }
        i += 1;
    }

    i = 0;
    while i < first.edits.len() {
        let mut j = 0;
        while j < second.edits.len() {
            let (a, b) = (&first.edits[i], &second.edits[j]);
            assert!(!equal(a.file.as_bytes(), b.file.as_bytes()) || !equal(a.key.as_bytes(), b.key.as_bytes()) || a.column != b.column, "two patches edit the same field");
            j += 1;
        }
        i += 1;
    }

    i = 0;
    while i < first.strings.len() {
        let mut j = 0;
        while j < second.strings.len() {
            let (a, b) = (&first.strings[i], &second.strings[j]);
            assert!(!equal(a.name.as_bytes(), b.name.as_bytes()) || equal(a.value.as_bytes(), b.value.as_bytes()), "two patches set one string differently");
            j += 1;
        }
        i += 1;
    }

    i = 0;
    while i < first.metas.len() {
        let mut j = 0;
        while j < second.metas.len() {
            let (a, b) = (&first.metas[i], &second.metas[j]);
            assert!(!equal(a.name.as_bytes(), b.name.as_bytes()) || equal(a.value.as_bytes(), b.value.as_bytes()), "two patches set one meta differently");
            j += 1;
        }
        i += 1;
    }

    i = 0;
    while i < first.builds.len() {
        let mut j = 0;
        while j < second.builds.len() {
            let (a, b) = (&first.builds[i], &second.builds[j]);
            assert!(
                !equal(a.id.as_bytes(), b.id.as_bytes()) || (equal(a.region.code().as_bytes(), b.region.code().as_bytes()) && equal(a.version.as_bytes(), b.version.as_bytes())),
                "two patches describe one build differently"
            );
            j += 1;
        }
        i += 1;
    }
}

const fn shared_sdk(patches: &[&Patch]) -> Option<u32> {
    let mut highest = 0;
    let mut p = 0;
    while p < patches.len() {
        let Some(level) = patches[p].sdk else {
            return None;
        };
        if level > highest {
            highest = level;
        }
        p += 1;
    }

    Some(highest)
}

const fn any_required(patches: &[&Patch]) -> bool {
    let mut p = 0;
    while p < patches.len() {
        if patches[p].required {
            return true;
        }
        p += 1;
    }

    false
}

const fn any_downloads(patches: &[&Patch]) -> bool {
    let mut p = 0;
    while p < patches.len() {
        if !patches[p].downloads.is_empty() {
            return true;
        }
        p += 1;
    }

    false
}

const fn any_language(patches: &[&Patch], language: Language) -> bool {
    let mut p = 0;
    while p < patches.len() {
        let mut i = 0;
        while i < patches[p].downloads.len() {
            if patches[p].downloads[i] as u8 == language as u8 {
                return true;
            }
            i += 1;
        }
        p += 1;
    }

    false
}

const fn any_editable(patches: &[&Patch]) -> bool {
    let mut p = 0;
    while p < patches.len() {
        if patches[p].editable {
            return true;
        }
        p += 1;
    }

    false
}

const fn any_trim(patches: &[&Patch]) -> bool {
    let mut p = 0;
    while p < patches.len() {
        if patches[p].trim {
            return true;
        }
        p += 1;
    }

    false
}

const fn any_cull(patches: &[&Patch]) -> bool {
    let mut p = 0;
    while p < patches.len() {
        if patches[p].cull {
            return true;
        }
        p += 1;
    }

    false
}

const fn earlier_meta(patches: &[&Patch], before: usize, name: &[u8]) -> bool {
    let mut p = 0;
    while p < before {
        let mut i = 0;
        while i < patches[p].metas.len() {
            if equal(patches[p].metas[i].name.as_bytes(), name) {
                return true;
            }
            i += 1;
        }
        p += 1;
    }

    false
}

const fn earlier_string(patches: &[&Patch], before: usize, name: &[u8]) -> bool {
    let mut p = 0;
    while p < before {
        let mut i = 0;
        while i < patches[p].strings.len() {
            if equal(patches[p].strings[i].name.as_bytes(), name) {
                return true;
            }
            i += 1;
        }
        p += 1;
    }

    false
}

const fn earlier_permission(patches: &[&Patch], before: usize, name: &[u8]) -> bool {
    let mut p = 0;
    while p < before {
        let mut i = 0;
        while i < patches[p].permissions.len() {
            if equal(patches[p].permissions[i].name().as_bytes(), name) {
                return true;
            }
            i += 1;
        }
        p += 1;
    }

    false
}

const fn earlier_file(patches: &[&Patch], before: usize, name: &[u8]) -> bool {
    let mut p = 0;
    while p < before {
        let mut i = 0;
        while i < patches[p].files.len() {
            if equal(patches[p].files[i].name.as_bytes(), name) {
                return true;
            }
            i += 1;
        }
        p += 1;
    }

    false
}

const fn earlier_asset(patches: &[&Patch], before: usize, name: &[u8]) -> bool {
    let mut p = 0;
    while p < before {
        let mut i = 0;
        while i < patches[p].assets.len() {
            if equal(patches[p].assets[i].as_bytes(), name) {
                return true;
            }
            i += 1;
        }
        p += 1;
    }

    false
}

const fn everyone_has(patches: &[&Patch], id: &[u8]) -> bool {
    let mut p = 0;
    while p < patches.len() {
        let mut found = false;
        let mut i = 0;
        while i < patches[p].builds.len() {
            if equal(patches[p].builds[i].id.as_bytes(), id) {
                found = true;
            }
            i += 1;
        }
        if !found {
            return false;
        }
        p += 1;
    }

    true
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
    use crate::{Build, Edit, File, Language, Patch, Permission, Region, Text};

    use super::{Note, note, note_len};

    const PATCH: Patch = Patch {
        name: "Offline",
        required: true,
        permissions: &[Permission::Remove("android.permission.INTERNET")],
        downloads: &[Language::Fr, Language::En],
        editable: true,
        cull: true,
        trim: true,
        files: &[File { name: "key.pem", content: b"hello" }],
        edits: &[Edit { file: "Table.tsv", key: "19", column: 2, value: "255" }, Edit { file: "Text.tsv", key: "line", column: 1, value: "two words, 100%" }],
        assets: &["event.tsv"],
        strings: &[Text { name: "popup", value: "※One line.\n※Two." }],
        metas: &[Text { name: "firebase_messaging_auto_init_enabled", value: "false" }],
        sdk: Some(24),
        builds: &[Build { id: "0a1b", region: Region::En, version: "15.7.0" }],
    };

    #[test]
    fn note_matches_format_1() {
        const N: usize = note_len(&[&PATCH]);
        let Note(bytes): Note<N> = note(&[&PATCH]);
        // "hello" in base64 is aGVsbG8=, the column is a plain number, spaces, percents and line breaks are percent-escaped, other text stays as it is
        let text = "format 1\nname Offline\nrequired true\npermission remove android.permission.INTERNET\nbundle downloads en fr\npacks editable\npacks cull\nlibraries cull\nfile key.pem aGVsbG8=\nedit Table.tsv 19 2 255\nedit Text.tsv line 1 two%20words,%20100%25\nasset event.tsv\nstring popup ※One%20line.%0A※Two.\nmeta firebase_messaging_auto_init_enabled false\nsdk minimum 24\nbuild 0a1b en 15.7.0\n".as_bytes();

        // Elf_Nhdr, then the owner padded to 8, then the text padded to 4 with NULs
        assert_eq!(bytes[..4], [7, 0, 0, 0]);
        assert_eq!(bytes[4..8], (text.len() as u32).to_le_bytes());
        assert_eq!(bytes[8..12], [1, 0, 0, 0]);
        assert_eq!(&bytes[12..20], b"Habaki\0\0");
        assert_eq!(&bytes[20..20 + text.len()], text);
        assert!(bytes[20 + text.len()..].iter().all(|&b| b == 0));
        assert_eq!(N, 20 + text.len().next_multiple_of(4));
    }

    const SECOND: Patch = Patch {
        name: "Second",
        permissions: &[Permission::Remove("android.permission.INTERNET"), Permission::Add("android.permission.VIBRATE")],
        edits: &[Edit { file: "Table.tsv", key: "20", column: 2, value: "1" }],
        downloads: &[Language::De, Language::En],
        assets: &["event.tsv", "extra.tsv"],
        strings: &[Text { name: "popup", value: "※One line.\n※Two." }],
        metas: &[Text { name: "firebase_messaging_auto_init_enabled", value: "false" }, Text { name: "delayed", value: "true" }],
        sdk: Some(26),
        builds: &[Build { id: "ffff", region: Region::En, version: "15.7.0" }, Build { id: "0a1b", region: Region::En, version: "15.7.0" }],
        ..Patch::DEFAULT
    };

    #[test]
    fn packed_patches_merge_into_one_note() {
        const PATCHES: &[&Patch] = &[&PATCH, &SECOND];
        const N: usize = note_len(PATCHES);
        let Note(bytes): Note<N> = note(PATCHES);
        // names joined, shared permission, language, asset, string and meta written once, languages in canonical order, edits in pack order, the higher minimum SDK, only the build both list
        let text = "format 1\nname Offline + Second\nrequired true\npermission remove android.permission.INTERNET\npermission add android.permission.VIBRATE\nbundle downloads en fr de\npacks editable\npacks cull\nlibraries cull\nfile key.pem aGVsbG8=\nedit Table.tsv 19 2 255\nedit Text.tsv line 1 two%20words,%20100%25\nedit Table.tsv 20 2 1\nasset event.tsv\nasset extra.tsv\nstring popup ※One%20line.%0A※Two.\nmeta firebase_messaging_auto_init_enabled false\nmeta delayed true\nsdk minimum 26\nbuild 0a1b en 15.7.0\n".as_bytes();

        assert_eq!(&bytes[20..20 + text.len()], text);
    }
}
