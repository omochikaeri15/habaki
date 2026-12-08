use std::{
    fs::File,
    io::Read,
    time::{SystemTime, UNIX_EPOCH},
};

use proxy::{log, save::Entry};

const LARGEST: u32 = 0x7fff_ffff;
const ENTROPY: &str = "/dev/urandom";
const N: usize = 624;
const M: usize = 397;

static SEED: Entry = Entry::new("offline.seed");

pub(super) fn value() -> u32 {
    SEED.read_or_write(decode, || {
        let seed = fresh();
        log::info(&format!("offline: schedule seed {seed} drawn for this account; the game saves it now"));
        (seed, seed.to_le_bytes().to_vec())
    })
}

pub(crate) fn existing() -> Option<u32> {
    SEED.read(decode)
}

fn decode(bytes: &[u8]) -> Option<u32> {
    bytes.try_into().ok().map(u32::from_le_bytes).filter(|seed| (1..=LARGEST).contains(seed))
}

fn fresh() -> u32 {
    let mut bytes = [0u8; 4];
    let read = File::open(ENTROPY).and_then(|mut file| file.read_exact(&mut bytes));
    let start = match read {
        Ok(()) => u32::from_le_bytes(bytes),
        Err(err) => {
            log::warn(&format!("offline: {ENTROPY} could not be read, the clock seeds the schedule instead: {err}"));
            SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |elapsed| elapsed.subsec_nanos() ^ elapsed.as_secs() as u32)
        }
    };

    let mut twister = Twister::new(start);
    (twister.next() >> 1) % LARGEST + 1
}

struct Twister {
    state: [u32; N],
    index: usize,
}

impl Twister {
    fn new(seed: u32) -> Self {
        let mut state = [0u32; N];
        state[0] = seed;
        for i in 1..N {
            state[i] = 1_812_433_253u32.wrapping_mul(state[i - 1] ^ (state[i - 1] >> 30)).wrapping_add(i as u32);
        }
        Self { state, index: N }
    }

    fn next(&mut self) -> u32 {
        if self.index >= N {
            for i in 0..N {
                let y = (self.state[i] & 0x8000_0000) | (self.state[(i + 1) % N] & 0x7fff_ffff);
                let mut next = self.state[(i + M) % N] ^ (y >> 1);
                if y & 1 != 0 {
                    next ^= 0x9908_b0df;
                }
                self.state[i] = next;
            }
            self.index = 0;
        }

        let mut y = self.state[self.index];
        self.index += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^ (y >> 18)
    }
}

