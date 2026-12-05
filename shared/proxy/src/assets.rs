use std::sync::OnceLock;

use super::{
    aes,
    apk::{self, Asset, Mode},
    listing::{Chunk, Failure, Index},
    log, md5,
};

const LIST: &str = "PatchLocal.list";
const PACK: &str = "PatchLocal.pack";
const LIST_KEY: &[u8] = b"pack";

enum Listing {
    Absent,
    Broken,
    Ready(Index),
}

static LISTING: OnceLock<Listing> = OnceLock::new();

pub fn read(name: &str) -> Option<Vec<u8>> {
    if !apk::ready() {
        return None;
    }

    match LISTING.get_or_init(load) {
        Listing::Absent => None,
        Listing::Broken => {
            log::error(&format!("{name} cannot be read: {LIST} could not be read"));
            None
        }
        Listing::Ready(index) => index.get(name).and_then(|chunk| fetch(name, chunk)),
    }
}

fn load() -> Listing {
    let Some(asset) = Asset::open(LIST, Mode::Streaming) else {
        return Listing::Absent;
    };

    let Some(bytes) = asset.whole() else {
        log::error(&format!("{LIST} could not be read whole; no asset file can be read"));
        return Listing::Broken;
    };

    let Some(plain) = md5::hex(&[LIST_KEY]).first_chunk::<16>().and_then(|key| aes::decrypt(key, bytes)) else {
        log::error(&format!("{LIST} could not be decrypted; no asset file can be read"));
        return Listing::Broken;
    };

    let Ok(text) = String::from_utf8(plain) else {
        log::error(&format!("{LIST} is not UTF-8 text; no asset file can be read"));
        return Listing::Broken;
    };

    Index::parse(&text).map_or_else(
        |(line, why)| {
            log::error(&format!("{LIST} is malformed at line {line} ({why}); no asset file can be read"));
            Listing::Broken
        },
        |index| {
            log::info(&format!("{LIST} lists {} asset files", index.count()));
            Listing::Ready(index)
        },
    )
}

fn fetch(name: &str, chunk: Chunk) -> Option<Vec<u8>> {
    let Some(mut pack) = Asset::open(PACK, Mode::Random) else {
        log::error(&format!("{name} cannot be read: {PACK} is missing"));
        return None;
    };

    chunk
        .extract(pack.length(), |offset, buffer| pack.read_at(offset, buffer))
        .inspect_err(|failure| match failure {
            Failure::Past(length) => log::error(&format!("{name} lies past the end of {PACK} (bytes {} to {}, the pack holds {length})", chunk.offset, chunk.offset + chunk.size)),
            Failure::Short(read) => log::error(&format!("{name} could not be read from {PACK}: {read} of {} bytes", chunk.size)),
        })
        .ok()
}
