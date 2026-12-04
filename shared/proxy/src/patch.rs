#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Region {
    Jp,
    En,
    Tw,
    Kr,
}

impl Region {
    pub(crate) const fn code(self) -> &'static str {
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Permission {
    Add(&'static str),
    Remove(&'static str),
}

impl Permission {
    pub(crate) const fn action(self) -> &'static str {
        match self {
            Self::Add(_) => "add",
            Self::Remove(_) => "remove",
        }
    }

    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Add(name) | Self::Remove(name) => name,
        }
    }
}

pub struct File {
    pub name: &'static str,
    pub content: &'static [u8],
}

pub struct Edit {
    pub file: &'static str,
    pub key: &'static str,
    pub column: u32,
    pub value: &'static str,
}

pub struct Text {
    pub name: &'static str,
    pub value: &'static str,
}

pub struct Patch {
    pub name: &'static str,
    pub required: bool,
    pub permissions: &'static [Permission],
    pub downloads: bool,
    pub editable: bool,
    pub files: &'static [File],
    pub edits: &'static [Edit],
    pub assets: &'static [&'static str],
    pub strings: &'static [Text],
    pub builds: &'static [Build],
}

impl Patch {
    pub const DEFAULT: Self = Self {
        name: "",
        required: false,
        permissions: &[],
        downloads: false,
        editable: false,
        files: &[],
        edits: &[],
        assets: &[],
        strings: &[],
        builds: &[],
    };
}
