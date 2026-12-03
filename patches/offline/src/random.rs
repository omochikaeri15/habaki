use super::seed;

const PROJECT_SEED: u32 = 0x4AB4_C1A5;

pub(crate) struct Stream(u32);

impl Stream {
    pub(crate) fn new(name: &str) -> Self {
        let hash = name.bytes().fold(0x811C_9DC5_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193));
        Self((hash ^ PROJECT_SEED ^ seed::value()).max(1))
    }

    pub(crate) fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 15;
        self.0 = x;
        x
    }

    pub(crate) fn below(&mut self, bound: usize) -> usize {
        if bound == 0 {
            return 0;
        }

        self.next() as usize % bound
    }
}
