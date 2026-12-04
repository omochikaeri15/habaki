use std::{collections::BTreeMap, str};

pub(crate) type Entries = BTreeMap<String, Vec<u8>>;

pub(crate) enum Read {
    Absent,
    Entries(Entries),
    Unknown(u16),
    Broken,
}

const MAGIC: &[u8; 6] = b"HABAKI";
const FORMAT: u16 = 1;
const FOOTER: usize = 16;
const TRAILER: usize = 32;
const LONGEST: usize = 64;

pub(crate) const fn valid(key: &[u8]) -> bool {
    if key.is_empty() || key.len() > LONGEST {
        return false;
    }

    let mut i = 0;
    while i < key.len() {
        let b = key[i];
        if !(b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'_' || b == b'-') {
            return false;
        }
        i += 1;
    }

    true
}

pub(crate) fn encode(entries: &Entries) -> Vec<u8> {
    let mut block = Vec::new();
    let mut count = 0u32;

    for (key, value) in entries {
        let (Ok(key_len), Ok(len)) = (u8::try_from(key.len()), u32::try_from(value.len())) else {
            continue;
        };
        block.push(key_len);
        block.extend_from_slice(key.as_bytes());
        block.extend_from_slice(&len.to_le_bytes());
        block.extend_from_slice(value);
        count += 1;
    }

    let Ok(size) = u32::try_from(block.len()) else {
        return Vec::new();
    };
    if count == 0 {
        return Vec::new();
    }

    block.extend_from_slice(&count.to_le_bytes());
    block.extend_from_slice(&size.to_le_bytes());
    block.extend_from_slice(&FORMAT.to_le_bytes());
    block.extend_from_slice(MAGIC);
    block
}

pub(crate) fn decode(save: &[u8]) -> Read {
    let Some(end) = save.len().checked_sub(TRAILER) else {
        return Read::Absent;
    };
    let Some(start) = end.checked_sub(FOOTER) else {
        return Read::Absent;
    };
    let Some(&[c0, c1, c2, c3, s0, s1, s2, s3, f0, f1, ref magic @ ..]) = save.get(start..end).and_then(|footer| <&[u8; FOOTER]>::try_from(footer).ok()) else {
        return Read::Absent;
    };
    if magic != MAGIC {
        return Read::Absent;
    }

    let format = u16::from_le_bytes([f0, f1]);
    if format != FORMAT {
        return Read::Unknown(format);
    }

    let count = u32::from_le_bytes([c0, c1, c2, c3]);
    let size = u32::from_le_bytes([s0, s1, s2, s3]);

    usize::try_from(size)
        .ok()
        .and_then(|size| start.checked_sub(size))
        .and_then(|first| save.get(first..start))
        .and_then(|block| entries(block, count))
        .map_or(Read::Broken, Read::Entries)
}

fn entries(mut rest: &[u8], count: u32) -> Option<Entries> {
    let mut entries = Entries::new();

    for _ in 0..count {
        let (&key_len, tail) = rest.split_first()?;
        let (key, tail) = tail.split_at_checked(usize::from(key_len))?;
        let (len, tail) = tail.split_first_chunk::<4>()?;
        let (value, tail) = tail.split_at_checked(usize::try_from(u32::from_le_bytes(*len)).ok()?)?;

        if !valid(key) {
            return None;
        }

        entries.entry(str::from_utf8(key).ok()?.to_owned()).or_insert_with(|| value.to_vec());
        rest = tail;
    }

    rest.is_empty().then_some(entries)
}

#[cfg(test)]
mod tests {
    use super::{Entries, Read, TRAILER, decode, encode};

    #[test]
    fn block_round_trips_and_keeps_what_it_does_not_know() {
        let mut entries = Entries::new();
        entries.insert("zz.later".to_owned(), b"someone else's data".to_vec());
        entries.insert("offline.seed".to_owned(), vec![1, 2, 3, 4]);

        // the game's own data, then the block, then the 32-byte hash the game appends
        let body = b"game data".as_slice();
        let block = encode(&entries);
        let save = [body, &block, &[b'f'; TRAILER]].concat();

        let Read::Entries(read) = decode(&save) else { panic!("the block was not found") };
        assert_eq!(read, entries);
        assert_eq!(encode(&read), block);

        // nothing to keep writes nothing, and a vanilla save has no block
        assert!(encode(&Entries::new()).is_empty());
        assert!(matches!(decode(&[body, &[b'f'; TRAILER]].concat()), Read::Absent));

        // a format this build does not know is dropped
        let mut newer = save;
        let at = newer.len() - TRAILER - 8;
        newer[at] = 2;
        assert!(matches!(decode(&newer), Read::Unknown(2)));
    }
}
