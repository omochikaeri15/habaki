const HEADER: &str = "recipe 1";
const LOCAL: u32 = 0x0403_4b50;
const CENTRAL: u32 = 0x0201_4b50;
const END: u32 = 0x0605_4b50;
const MADE_BY: u16 = 20;
const NEEDED: u16 = 10;
const DATE: u16 = 0x21;
const CRC_DIGITS: usize = 8;

pub(crate) trait Source {
    fn read_at(&mut self, offset: u64, buffer: &mut [u8]) -> usize;
}

pub(crate) struct Entry<'a> {
    pub(crate) size: u64,
    crc: u32,
    pub(crate) name: &'a str,
    pub(crate) pieces: Vec<(u64, u64)>,
}

enum Part {
    Bytes(Vec<u8>),
    Store { offset: u64, length: u64 },
}

impl Part {
    fn len(&self) -> u64 {
        match self {
            Self::Bytes(bytes) => bytes.len() as u64,
            Self::Store { length, .. } => *length,
        }
    }
}

pub(crate) struct Zip {
    parts: Vec<(u64, Part)>,
    pub(crate) length: u64,
}

impl Zip {
    pub(crate) fn new(recipe: &str) -> Option<Self> {
        build(&entries(recipe)?)
    }

    pub(crate) fn read(&self, source: &mut impl Source, at: u64, buffer: &mut [u8]) -> usize {
        let mut filled = 0;
        let mut position = at;
        let mut index = self.parts.partition_point(|(start, _)| *start <= at).saturating_sub(1);

        while filled < buffer.len()
            && let Some((start, part)) = self.parts.get(index)
        {
            let skip = position.saturating_sub(*start);
            let room = &mut buffer[filled..];
            let got = match part {
                Part::Bytes(bytes) => {
                    let rest = usize::try_from(skip).ok().and_then(|skip| bytes.get(skip..)).unwrap_or(&[]);
                    let count = rest.len().min(room.len());
                    room[..count].copy_from_slice(&rest[..count]);
                    count
                }
                Part::Store { offset, length } => {
                    let count = usize::try_from(length.saturating_sub(skip)).map_or(room.len(), |left| left.min(room.len()));
                    source.read_at(offset + skip, &mut room[..count])
                }
            };

            filled += got;
            position += got as u64;

            if position >= start + part.len() {
                index += 1;
            } else if got == 0 {
                break;
            }
        }

        filled
    }
}

pub(crate) fn entries(text: &str) -> Option<Vec<Entry<'_>>> {
    let mut lines = text.lines();
    (lines.next()? == HEADER).then_some(())?;

    let mut entries: Vec<Entry> = Vec::new();
    for line in lines {
        match line.split_once(' ')? {
            ("entry", rest) => {
                let mut fields = rest.splitn(3, ' ');
                let size = fields.next()?.parse().ok()?;
                let crc = fields.next().filter(|digits| digits.len() == CRC_DIGITS).and_then(|digits| u32::from_str_radix(digits, 16).ok())?;
                let name = fields.next().filter(|name| !name.is_empty())?;
                entries.push(Entry { size, crc, name, pieces: Vec::new() });
            }
            ("piece", rest) => {
                let (offset, length) = rest.split_once(' ')?;
                entries.last_mut()?.pieces.push((offset.parse().ok()?, length.parse().ok()?));
            }
            _ => return None,
        }
    }

    entries.iter().all(|entry| entry.pieces.iter().map(|(_, length)| length).sum::<u64>() == entry.size).then_some(entries)
}

fn build(entries: &[Entry]) -> Option<Zip> {
    let count = u16::try_from(entries.len()).ok()?;
    let mut parts = Vec::new();
    let mut central = Vec::new();
    let mut at = 0u64;

    for entry in entries {
        let name = entry.name.as_bytes();
        let name_len = u16::try_from(name.len()).ok()?;
        let size = u32::try_from(entry.size).ok()?;
        let offset = u32::try_from(at).ok()?;

        let mut local = Vec::with_capacity(30 + name.len());
        put32(&mut local, LOCAL);
        put16s(&mut local, &[NEEDED, 0, 0, 0, DATE]);
        put32s(&mut local, &[entry.crc, size, size]);
        put16s(&mut local, &[name_len, 0]);
        local.extend_from_slice(name);
        let start = at;
        at += local.len() as u64;
        parts.push((start, Part::Bytes(local)));

        for &(offset, length) in entry.pieces.iter().filter(|(_, length)| *length > 0) {
            parts.push((at, Part::Store { offset, length }));
            at += length;
        }

        put32(&mut central, CENTRAL);
        put16s(&mut central, &[MADE_BY, NEEDED, 0, 0, 0, DATE]);
        put32s(&mut central, &[entry.crc, size, size]);
        put16s(&mut central, &[name_len, 0, 0, 0, 0]);
        put32s(&mut central, &[0, offset]);
        central.extend_from_slice(name);
    }

    let directory = u32::try_from(central.len()).ok()?;
    put32(&mut central, END);
    put16s(&mut central, &[0, 0, count, count]);
    put32s(&mut central, &[directory, u32::try_from(at).ok()?]);
    put16s(&mut central, &[0]);

    let start = at;
    at += central.len() as u64;
    parts.push((start, Part::Bytes(central)));
    u32::try_from(at).ok()?;

    Some(Zip { parts, length: at })
}

fn put16s(bytes: &mut Vec<u8>, values: &[u16]) {
    values.iter().for_each(|value| bytes.extend_from_slice(&value.to_le_bytes()));
}

fn put32(bytes: &mut Vec<u8>, value: u32) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

fn put32s(bytes: &mut Vec<u8>, values: &[u32]) {
    values.iter().for_each(|&value| put32(bytes, value));
}

#[cfg(test)]
mod tests {
    use super::{Source, Zip};

    struct Memory(Vec<u8>);

    impl Source for Memory {
        fn read_at(&mut self, offset: u64, buffer: &mut [u8]) -> usize {
            let rest = &self.0[offset as usize..];
            let count = rest.len().min(buffer.len());
            buffer[..count].copy_from_slice(&rest[..count]);
            count
        }
    }

    fn crc32(bytes: &[u8]) -> u32 {
        !bytes.iter().fold(!0u32, |crc, &byte| (0..8).fold(crc ^ u32::from(byte), |crc, _| if crc & 1 == 1 { (crc >> 1) ^ 0xedb8_8320 } else { crc >> 1 }))
    }

    fn u16_at(bytes: &[u8], at: usize) -> usize {
        u16::from_le_bytes([bytes[at], bytes[at + 1]]) as usize
    }

    fn u32_at(bytes: &[u8], at: usize) -> u32 {
        u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
    }

    #[test]
    fn rebuilt_zip_is_whole_and_resumes_anywhere() {
        let mut store = Memory(b"..HELLO..WORLD..onlyone".to_vec());
        let first = b"HELLOWORLD";
        let second = b"onlyone";
        let recipe = format!(
            "recipe 1\nentry 10 {:08x} first.pack\npiece 2 5\npiece 9 5\nentry 0 00000000 empty.list\nentry 7 {:08x} second.list\npiece 16 7\n",
            crc32(first),
            crc32(second)
        );
        let zip = Zip::new(&recipe).expect("the recipe should parse");

        let mut whole = vec![0; zip.length as usize];
        assert_eq!(zip.read(&mut store, 0, &mut whole), whole.len());

        // walk it like a reader would: end record, then each central entry back to its local header
        let end = whole.len() - 22;
        assert_eq!(u32_at(&whole, end), 0x0605_4b50);
        assert_eq!(u16_at(&whole, end + 10), 3);
        let mut central = u32_at(&whole, end + 16) as usize;
        for (name, data) in [("first.pack", &first[..]), ("empty.list", &[][..]), ("second.list", &second[..])] {
            assert_eq!(u32_at(&whole, central), 0x0201_4b50);
            let local = u32_at(&whole, central + 42) as usize;
            assert_eq!(u32_at(&whole, local), 0x0403_4b50);
            assert_eq!(u16_at(&whole, local + 6) & 8, 0, "no data descriptors");
            assert_eq!(u16_at(&whole, local + 8), 0, "stored");
            assert_eq!(u32_at(&whole, local + 14), crc32(data));
            assert_eq!(u32_at(&whole, local + 18) as usize, data.len());
            assert_eq!(u32_at(&whole, local + 22) as usize, data.len());
            let name_len = u16_at(&whole, local + 26);
            assert_eq!(&whole[local + 30..local + 30 + name_len], name.as_bytes());
            assert_eq!(&whole[local + 30 + name_len..local + 30 + name_len + data.len()], data);
            central += 46 + u16_at(&whole, central + 28);
        }

        // a resume from any byte, in odd chunk sizes, must give the same bytes
        for start in 0..whole.len() {
            let mut resumed = Vec::new();
            let mut chunk = [0; 7];
            while let read @ 1.. = zip.read(&mut store, (start + resumed.len()) as u64, &mut chunk) {
                resumed.extend_from_slice(&chunk[..read]);
            }
            assert_eq!(resumed, whole[start..]);
        }
    }

    #[test]
    fn broken_recipes_are_refused() {
        assert!(Zip::new("recipe 2\n").is_none());
        assert!(Zip::new("recipe 1\nentry 5 0000000g a\npiece 0 5\n").is_none());
        assert!(Zip::new("recipe 1\nentry 5 00000000 a\npiece 0 4\n").is_none());
        assert!(Zip::new("recipe 1\npiece 0 4\n").is_none());
    }
}
