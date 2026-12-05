use std::array;

const BLOCK: usize = 16;
const ROUNDS: usize = 10;

static SBOX: [u8; 256] = sbox();
static INVERSE: [u8; 256] = invert(sbox());
static TABLE: [u32; 256] = table(invert(sbox()));

struct Schedule {
    keys: [[u32; 4]; ROUNDS + 1],
}

impl Schedule {
    fn new(key: &[u8; BLOCK]) -> Self {
        let mut words = [0u32; 4 * (ROUNDS + 1)];
        for (word, chunk) in words.iter_mut().zip(key.as_chunks::<4>().0) {
            *word = u32::from_le_bytes(*chunk);
        }

        let mut constant = 1u8;
        for at in 4..words.len() {
            let mut word = words[at - 1];
            if at % 4 == 0 {
                word = substitute(word.rotate_right(8)) ^ u32::from(constant);
                constant = double(constant);
            }
            words[at] = words[at - 4] ^ word;
        }

        let rounds = words.as_chunks::<4>().0;
        let keys = array::from_fn(|round| match round {
            0 => rounds[ROUNDS],
            ROUNDS => rounds[0],
            _ => rounds[ROUNDS - round].map(|word| column(substitute(word))),
        });

        Self { keys }
    }

    fn decrypt(&self, block: &mut [u8; BLOCK]) {
        let mut state = [0u32; 4];
        for ((word, chunk), key) in state.iter_mut().zip(block.as_chunks::<4>().0).zip(self.keys[0]) {
            *word = u32::from_le_bytes(*chunk) ^ key;
        }

        for key in &self.keys[1..ROUNDS] {
            state = array::from_fn(|at| column(gather(&state, at)) ^ key[at]);
        }

        for ((chunk, at), key) in block.as_chunks_mut::<4>().0.iter_mut().zip(0..4).zip(self.keys[ROUNDS]) {
            let word = u32::from_le_bytes(gather(&state, at).to_le_bytes().map(|byte| INVERSE[usize::from(byte)]));
            *chunk = (word ^ key).to_le_bytes();
        }
    }
}

pub fn decrypt(key: &[u8; BLOCK], mut data: Vec<u8>) -> Option<Vec<u8>> {
    if data.is_empty() || !data.len().is_multiple_of(BLOCK) {
        return None;
    }

    let schedule = Schedule::new(key);
    for block in data.as_chunks_mut::<BLOCK>().0 {
        schedule.decrypt(block);
    }

    let padding = usize::from(*data.last()?);
    let kept = data.len().checked_sub(padding).filter(|_| (1..=BLOCK).contains(&padding))?;
    data[kept..].iter().all(|&byte| usize::from(byte) == padding).then_some(())?;
    data.truncate(kept);
    Some(data)
}

fn gather(state: &[u32; 4], at: usize) -> u32 {
    (0..4).fold(0, |word, row| word | (state[(at + 4 - row) % 4] & (0xff << (8 * row))))
}

fn column(word: u32) -> u32 {
    word.to_le_bytes().iter().zip(0..4u32).fold(0, |out, (&byte, row)| out ^ TABLE[usize::from(byte)].rotate_left(8 * row))
}

fn substitute(word: u32) -> u32 {
    u32::from_le_bytes(word.to_le_bytes().map(|byte| SBOX[usize::from(byte)]))
}

const fn double(byte: u8) -> u8 {
    (byte << 1) ^ if byte & 0x80 != 0 { 0x1b } else { 0 }
}

const fn times(mut byte: u8, mut factor: u8) -> u8 {
    let mut product = 0;
    while factor != 0 {
        if factor & 1 != 0 {
            product ^= byte;
        }
        byte = double(byte);
        factor >>= 1;
    }
    product
}

const fn sbox() -> [u8; 256] {
    let mut sbox = [0x63u8; 256];
    let (mut p, mut q) = (1u8, 1u8);
    loop {
        p ^= double(p);
        q ^= q << 1;
        q ^= q << 2;
        q ^= q << 4;
        if q & 0x80 != 0 {
            q ^= 0x09;
        }
        sbox[p as usize] = q ^ q.rotate_left(1) ^ q.rotate_left(2) ^ q.rotate_left(3) ^ q.rotate_left(4) ^ 0x63;
        if p == 1 {
            break sbox;
        }
    }
}

const fn invert(sbox: [u8; 256]) -> [u8; 256] {
    let mut inverse = [0u8; 256];
    let mut at = 0;
    while at < 256 {
        inverse[sbox[at] as usize] = at as u8;
        at += 1;
    }
    inverse
}

const fn table(inverse: [u8; 256]) -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut at = 0;
    while at < 256 {
        let byte = inverse[at];
        table[at] = u32::from_le_bytes([times(byte, 14), times(byte, 9), times(byte, 13), times(byte, 11)]);
        at += 1;
    }
    table
}

#[cfg(test)]
mod tests {
    use super::decrypt;

    fn bytes(hex: &str) -> Vec<u8> {
        (0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap()).collect()
    }

    #[test]
    fn fips_197_vector_decrypts_and_unpads() {
        // FIPS-197 appendix C.1, then one block of PKCS7 padding under the same key
        let key: [u8; 16] = bytes("000102030405060708090a0b0c0d0e0f").try_into().unwrap();
        let cipher = bytes("69c4e0d86a7b0430d8cdb78070b4c55a954f64f2e4e86e9eee82d20216684899");
        assert_eq!(decrypt(&key, cipher.clone()), Some(bytes("00112233445566778899aabbccddeeff")));
        assert_eq!(decrypt(&key, cipher[..16].to_vec()), None, "0xff is not padding");
        assert_eq!(decrypt(&key, cipher[..20].to_vec()), None);
    }
}
