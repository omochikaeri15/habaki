use std::ops::RangeInclusive;

use proxy::md5;

const TRAILER: usize = 32;
const VERSION: usize = 4;

pub(crate) struct Rules {
    pub(crate) salt: &'static [u8],
    pub(crate) others: &'static [&'static [u8]],
    pub(crate) versions: RangeInclusive<i32>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    Valid,
    Foreign,
    Newer(i32),
    Older,
    Unknown,
}

pub(crate) fn verify(save: &[u8], rules: &Rules) -> Verdict {
    let Some((body, trailer)) = split(save) else {
        return Verdict::Unknown;
    };

    let signed = |salt: &[u8]| md5::hex(&[salt, body]).as_slice() == trailer;
    if !signed(rules.salt) {
        return if rules.others.iter().any(|salt| signed(salt)) { Verdict::Foreign } else { Verdict::Unknown };
    }

    let version = i32::from_le_bytes([body[0], body[1], body[2], body[3]]);
    if version > *rules.versions.end() {
        Verdict::Newer(version)
    } else if version < *rules.versions.start() {
        Verdict::Older
    } else {
        Verdict::Valid
    }
}

pub(crate) fn lowered(save: &[u8], rules: &Rules) -> Option<Vec<u8>> {
    let (body, _) = split(save)?;
    let body = [&rules.versions.end().to_le_bytes()[..], &body[VERSION..]].concat();
    let trailer = md5::hex(&[rules.salt, &body]);
    Some([&body[..], &trailer].concat())
}

fn split(save: &[u8]) -> Option<(&[u8], &[u8])> {
    save.len().checked_sub(TRAILER).filter(|&end| end >= VERSION).map(|end| save.split_at(end))
}

#[cfg(test)]
mod tests {
    use super::{Rules, Verdict, lowered, md5, verify};

    const RULES: Rules = Rules { salt: b"battlecatsen", others: &[b"battlecats"], versions: 20..=150_700 };

    fn save(salt: &[u8], version: i32) -> Vec<u8> {
        let body = [&version.to_le_bytes()[..], b"the rest of the game's fields"].concat();
        let trailer = md5::hex(&[salt, &body]);
        [&body[..], &trailer].concat()
    }

    #[test]
    fn only_this_regions_saves_in_range_pass() {
        assert_eq!(verify(&save(b"battlecatsen", 150_700), &RULES), Verdict::Valid);
        assert_eq!(verify(&save(b"battlecatsen", 20), &RULES), Verdict::Valid);

        // signed for another region, or by nobody
        assert_eq!(verify(&save(b"battlecats", 150_700), &RULES), Verdict::Foreign);
        assert_eq!(verify(&save(b"someone", 150_700), &RULES), Verdict::Unknown);

        // a newer game, an ancient one, and a file too short to hold anything
        assert_eq!(verify(&save(b"battlecatsen", 150_800), &RULES), Verdict::Newer(150_800));
        assert_eq!(verify(&save(b"battlecatsen", 9), &RULES), Verdict::Older);
        assert_eq!(verify(&[0; 35], &RULES), Verdict::Unknown);

        // one flipped byte breaks the trailer
        let mut damaged = save(b"battlecatsen", 150_700);
        damaged[6] ^= 1;
        assert_eq!(verify(&damaged, &RULES), Verdict::Unknown);
    }

    #[test]
    fn a_newer_save_is_restamped_and_resigned() {
        // the game refuses anything above its own version, so the stamp comes down and the hash follows
        let newer = save(b"battlecatsen", 150_800);
        let Some(restamped) = lowered(&newer, &RULES) else { panic!("a whole save was not restamped") };
        assert_eq!(restamped, save(b"battlecatsen", 150_700));
        assert_eq!(verify(&restamped, &RULES), Verdict::Valid);
    }
}
