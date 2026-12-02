#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Region {
    Jp,
    En,
    Tw,
    Kr,
}

impl Region {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Jp => "jp",
            Self::En => "en",
            Self::Tw => "tw",
            Self::Kr => "kr",
        }
    }
}

pub struct Build {
    pub id: &'static str,
    pub region: Region,
    pub version: &'static str,
}

impl Build {
    #[cfg(target_os = "android")]
    pub(crate) fn matches(&self, id: &[u8]) -> bool {
        const HEX: &[u8; 16] = b"0123456789abcdef";

        self.id.len() == id.len() * 2
            && self.id.as_bytes().chunks(2).zip(id).all(|(pair, &byte)| pair == [HEX[usize::from(byte >> 4)], HEX[usize::from(byte & 0xf)]])
    }
}

pub struct Patch {
    pub name: &'static str,
    pub required: bool,
    pub builds: &'static [Build],
}
