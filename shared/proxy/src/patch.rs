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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Language {
    En,
    Ja,
    Tw,
    Ko,
    Fr,
    It,
    De,
    Es,
    Th,
}

impl Language {
    pub const ALL: [Self; 9] = [Self::En, Self::Ja, Self::Tw, Self::Ko, Self::Fr, Self::It, Self::De, Self::Es, Self::Th];

    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ja => "ja",
            Self::Tw => "tw",
            Self::Ko => "ko",
            Self::Fr => "fr",
            Self::It => "it",
            Self::De => "de",
            Self::Es => "es",
            Self::Th => "th",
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
    pub downloads: &'static [Language],
    pub editable: bool,
    pub cull: bool,
    pub trim: bool,
    pub files: &'static [File],
    pub edits: &'static [Edit],
    pub assets: &'static [&'static str],
    pub strings: &'static [Text],
    pub metas: &'static [Text],
    pub sdk: Option<u32>,
    pub builds: &'static [Build],
}

impl Patch {
    pub const DEFAULT: Self = Self {
        name: "",
        required: false,
        permissions: &[],
        downloads: &[],
        editable: false,
        cull: false,
        trim: false,
        files: &[],
        edits: &[],
        assets: &[],
        strings: &[],
        metas: &[],
        sdk: None,
        builds: &[],
    };
}
