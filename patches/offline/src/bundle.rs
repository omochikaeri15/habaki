use std::{ffi::c_int, sync::OnceLock};

use proxy::{
    aes,
    apk::{self, Asset, Mode},
    log, md5,
};

use super::payload::{List, Source, Zip};

const STORE: &str = "ServerLocal.pack";
const LIST: &str = "ServerLocal.list";
const LIST_KEY: &[u8] = b"battlecats";

enum Bundle {
    Absent,
    Broken,
    Ready(List),
}

static BUNDLE: OnceLock<Bundle> = OnceLock::new();

pub(crate) fn list() -> Option<&'static List> {
    let Bundle::Ready(list) = bundle()? else {
        return None;
    };
    Some(list)
}

fn bundle() -> Option<&'static Bundle> {
    apk::ready().then(|| BUNDLE.get_or_init(load))
}

fn load() -> Bundle {
    let Some(asset) = Asset::open(LIST, Mode::Streaming) else {
        log::info(&format!("offline: no {LIST} among the assets; every payload is refused as the CDN would"));
        return Bundle::Absent;
    };

    let Some(bytes) = asset.whole() else {
        log::error(&format!("offline: {LIST} could not be read whole; bundled downloads are off"));
        return Bundle::Broken;
    };

    let Some(plain) = md5::hex(&[LIST_KEY]).first_chunk::<16>().and_then(|key| aes::decrypt(key, bytes)) else {
        log::error(&format!("offline: {LIST} could not be decrypted; bundled downloads are off"));
        return Bundle::Broken;
    };

    let Ok(text) = String::from_utf8(plain) else {
        log::error(&format!("offline: {LIST} is not UTF-8 text; bundled downloads are off"));
        return Bundle::Broken;
    };

    List::parse(&text).map_or_else(
        |line| {
            log::error(&format!("offline: {LIST} is malformed at line {line}; bundled downloads are off"));
            Bundle::Broken
        },
        |list| {
            log::info(&format!("offline: {LIST} lists {} bundled entries", list.entries().len()));
            Bundle::Ready(list)
        },
    )
}

pub(crate) enum Unavailable {
    Refused,
    Broken,
}

impl Source for Asset {
    fn read_at(&mut self, offset: u64, buffer: &mut [u8]) -> usize {
        Asset::read_at(self, offset, buffer)
    }
}

pub(crate) struct Payload {
    zip: Zip,
    store: Asset,
    cursor: u64,
    pub(crate) start: u64,
    pub(crate) length: u64,
}

impl Payload {
    pub(crate) fn open(name: &str, start: u64) -> Result<Self, Unavailable> {
        let entries = match bundle() {
            Some(Bundle::Ready(list)) => list.download(name).ok_or(Unavailable::Refused)?,
            Some(Bundle::Broken) => {
                log::error(&format!("offline: {name} cannot be built: {LIST} could not be read"));
                return Err(Unavailable::Broken);
            }
            Some(Bundle::Absent) | None => return Err(Unavailable::Refused),
        };

        let zip = Zip::new(entries).ok_or_else(|| {
            log::error(&format!("offline: {name} has more entries or bytes than a zip without zip64 holds"));
            Unavailable::Broken
        })?;

        if start > zip.length {
            log::error(&format!("offline: {name} was asked from byte {start}, past its end at {}", zip.length));
            return Err(Unavailable::Broken);
        }

        let store = Asset::open(STORE, Mode::Random).ok_or_else(|| {
            log::error(&format!("offline: {STORE} is missing"));
            Unavailable::Broken
        })?;

        let length = zip.length;
        Ok(Self { zip, store, cursor: start, start, length })
    }

    pub(crate) fn read(&mut self, buffer: &mut [u8]) -> usize {
        let read = self.zip.read(&mut self.store, self.cursor, buffer);
        self.cursor += read as u64;
        read
    }
}

pub(crate) fn descriptor() -> Option<(c_int, u64)> {
    Asset::open(STORE, Mode::Random)?.descriptor()
}

pub(crate) fn peek(offset: u64, buffer: &mut [u8]) -> usize {
    Asset::open(STORE, Mode::Random).map_or(0, |mut store| store.read_at(offset, buffer))
}
