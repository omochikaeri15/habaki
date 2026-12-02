use std::sync::OnceLock;

use proxy::log;
use rsa::{
    RsaPrivateKey,
    pkcs1v15::SigningKey,
    pkcs8::DecodePrivateKey,
    sha2::Sha256,
    signature::{SignatureEncoding, Signer},
};

const KEY: &str = include_str!("../data/server.pem");
const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

static SIGNER: OnceLock<Option<SigningKey<Sha256>>> = OnceLock::new();

pub(crate) fn signature(body: &[u8]) -> Option<String> {
    let signer = SIGNER.get_or_init(|| {
        RsaPrivateKey::from_pkcs8_pem(KEY)
            .map(SigningKey::<Sha256>::new)
            .map_err(|err| log::error(&format!("offline: the server key could not be read: {err}")))
            .ok()
    });

    signer.as_ref().map(|signer| base64(&signer.sign(body).to_bytes()))
}

fn base64(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);

    for chunk in bytes.chunks(3) {
        let value = u32::from(chunk[0]) << 16 | chunk.get(1).map_or(0, |&b| u32::from(b) << 8) | chunk.get(2).map_or(0, |&b| u32::from(b));
        let digit = |shift: u32| char::from(ALPHABET[(value >> shift) as usize & 63]);

        text.push(digit(18));
        text.push(digit(12));
        text.push(if chunk.len() > 1 { digit(6) } else { '=' });
        text.push(if chunk.len() > 2 { digit(0) } else { '=' });
    }

    text
}
