use std::collections::HashMap;

const ALIGN: u64 = 16;

#[derive(Clone, Copy)]
pub(crate) struct Chunk {
    pub(crate) offset: u64,
    pub(crate) size: u64,
}

pub(crate) enum Failure {
    Past(u64),
    Short(usize),
}

pub(crate) struct Index(HashMap<String, Chunk>);

impl Index {
    pub(crate) fn parse(text: &str) -> Result<Self, (usize, &'static str)> {
        let mut lines = (1usize..).zip(text.strip_suffix('\n').unwrap_or(text).split('\n'));
        let count = lines.next().and_then(|(_, line)| number(line)).ok_or((1, "the first line is not a count"))?;

        let mut files = HashMap::new();
        for (at, line) in lines {
            let (name, chunk) = entry(line).map_err(|why| (at, why))?;
            if files.insert(name.to_owned(), chunk).is_some() {
                return Err((at, "the name is listed twice"));
            }
        }

        (files.len() as u64 == count).then_some(Self(files)).ok_or((1, "the count does not match the lines that follow"))
    }

    pub(crate) fn get(&self, name: &str) -> Option<Chunk> {
        self.0.get(name).copied()
    }

    pub(crate) fn count(&self) -> usize {
        self.0.len()
    }
}

impl Chunk {
    pub(crate) fn extract(self, length: u64, mut read_at: impl FnMut(u64, &mut [u8]) -> usize) -> Result<Vec<u8>, Failure> {
        let size = self
            .offset
            .checked_add(self.size)
            .filter(|&end| end <= length)
            .and_then(|_| usize::try_from(self.size).ok())
            .ok_or(Failure::Past(length))?;

        let mut bytes = vec![0u8; size];
        let mut filled = 0;

        while filled < size
            && let read @ 1.. = read_at(self.offset + filled as u64, &mut bytes[filled..])
        {
            filled += read;
        }

        (filled == size).then_some(bytes).ok_or(Failure::Short(filled))
    }
}

fn entry(line: &str) -> Result<(&str, Chunk), &'static str> {
    let mut columns = line.split(',');
    let (Some(name), Some(offset), Some(size), None) = (columns.next(), columns.next(), columns.next(), columns.next()) else {
        return Err("the line is not name,offset,size");
    };

    if name.is_empty() || !name.bytes().all(|byte| byte > b' ' && byte != 0x7f) {
        return Err("the name is empty or holds spaces or control characters");
    }

    let (Some(offset), Some(size)) = (number(offset), number(size)) else {
        return Err("the offset or the size is not a number");
    };

    if !offset.is_multiple_of(ALIGN) {
        return Err("the offset is not on a 16-byte boundary");
    }

    offset.checked_add(size).ok_or("the chunk ends past the largest offset")?;
    Ok((name, Chunk { offset, size }))
}

fn number(text: &str) -> Option<u64> {
    text.bytes().all(|byte| byte.is_ascii_digit()).then_some(text)?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::{Failure, Index};

    fn error(text: &str) -> Option<(usize, &'static str)> {
        Index::parse(text).err()
    }

    #[test]
    fn list_is_read_strictly() {
        let index = Index::parse("2\nevent.tsv,0,21\nnames.tsv,32,0").expect("a list without the last newline still parses");
        assert_eq!(index.count(), 2);
        assert_eq!(index.get("names.tsv").map(|chunk| (chunk.offset, chunk.size)), Some((32, 0)));
        assert!(index.get("other.tsv").is_none());
        assert_eq!(Index::parse("0\n").map(|index| index.count()).ok(), Some(0));

        // the line that breaks is named, and a wrong count blames the count line
        assert_eq!(error("2\nevent.tsv,0,21\nnames tsv,32,0\n"), Some((3, "the name is empty or holds spaces or control characters")));
        assert_eq!(error("1\nevent.tsv,8,4\n"), Some((2, "the offset is not on a 16-byte boundary")));
        assert_eq!(error("3\na,0,1\nb,16,1\n"), Some((1, "the count does not match the lines that follow")));
        assert_eq!(error("+1\na,0,1\n").map(|(line, _)| line), Some(1));
        assert_eq!(error("1\na,0,1,2\n").map(|(line, _)| line), Some(2));
        assert_eq!(error("1\na,0\n").map(|(line, _)| line), Some(2));
        assert_eq!(error("1\na,0,-1\n").map(|(line, _)| line), Some(2));
        assert_eq!(error("1\na,0,1\r\n").map(|(line, _)| line), Some(2));
        assert_eq!(error("2\na,0,1\n\n").map(|(line, _)| line), Some(3));
        assert_eq!(error("2\na,0,1\na,16,1\n"), Some((3, "the name is listed twice")));
        assert_eq!(error("1\na,16,18446744073709551600\n").map(|(line, _)| line), Some(2));
        assert_eq!(error("").map(|(line, _)| line), Some(1));
    }

    #[test]
    fn chunks_come_out_of_the_pack() {
        // two files, the second starting on the next 16-byte boundary
        let pack = b"first file......second file".as_slice();
        let index = Index::parse("2\nfirst.tsv,0,10\nsecond.tsv,16,11\n").expect("the list should parse");
        let stingy = |offset: u64, buffer: &mut [u8]| {
            let rest = &pack[offset as usize..];
            let count = rest.len().min(buffer.len()).min(3);
            buffer[..count].copy_from_slice(&rest[..count]);
            count
        };

        let first = index.get("first.tsv").expect("first is listed");
        assert_eq!(first.extract(pack.len() as u64, stingy).ok().as_deref(), Some(b"first file".as_slice()));
        let second = index.get("second.tsv").expect("second is listed");
        assert_eq!(second.extract(pack.len() as u64, stingy).ok().as_deref(), Some(b"second file".as_slice()));

        // an entry past the pack is refused before anything is read, and a pack that stops early is caught
        assert!(matches!(second.extract(20, |_, _| panic!("nothing should be read")), Err(Failure::Past(20))));
        assert!(matches!(second.extract(pack.len() as u64, |_, _| 0), Err(Failure::Short(0))));
    }
}
