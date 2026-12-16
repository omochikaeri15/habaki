use proxy::{Build, image, log};

struct Site {
    build: &'static str,
    head: usize,
    expected: &'static [u8],
    resume: usize,
    done: usize,
    read: usize,
    end: u32,
}

const TABLE: &[Site] = &[
    Site {
        build: "11b681f0f4ade956a112e09769917aed4d6c2b0e",
        head: 0xaa_54da,
        expected: &[0x48, 0x89, 0xdf, 0xe8, 0x4e, 0xf1, 0x8d, 0xff, 0x84, 0xc0, 0x74, 0x1e, 0x4c, 0x89, 0xf7],
        resume: 0xaa_54e9,
        done: 0xaa_5504,
        read: 0x38_4630,
        end: 0x2c_0f58,
    },
    Site {
        build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a",
        head: 0x9e_4d04,
        expected: &[0xe0, 0xa3, 0x09, 0x91, 0x86, 0x6f, 0xe6, 0x97, 0x40, 0x01, 0x00, 0x36, 0xa8, 0x43, 0x02, 0xd1],
        resume: 0x9e_4d14,
        done: 0x9e_4d34,
        read: 0x38_0b20,
        end: 0x2c_0f58,
    },
    Site {
        build: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e",
        head: 0x94_a7d8,
        expected: &[0x04, 0x00, 0xa0, 0xe1, 0x08, 0xe2, 0xe3, 0xeb, 0x00, 0x00, 0x50, 0xe3, 0x09, 0x00, 0x00, 0x0a],
        resume: 0x94_a7e8,
        done: 0x94_a810,
        read: 0x24_3004,
        end: 0x28_a46c,
    },
    Site {
        build: "5dceb1d1188b0bede090e70987aa823161a08844",
        head: 0xac_d4c2,
        expected: &[0x8d, 0x85, 0xf8, 0xfe, 0xff, 0xff, 0x89, 0x04, 0x24, 0xe8, 0xc0, 0x5d, 0x84, 0xff, 0x84, 0xc0, 0x74, 0x2f],
        resume: 0xac_d4d4,
        done: 0xac_d503,
        read: 0x31_3290,
        end: 0x28_a400,
    },
];

pub(crate) fn install(build: &Build) -> bool {
    let Some(site) = TABLE.iter().find(|site| site.build == build.id) else {
        log::error("unsealed: no enemy name list address for this build");
        return false;
    };

    let Some(base) = image::base() else {
        log::error("unsealed: the game library's base could not be found");
        return false;
    };

    if !image::holds(base, site.head, site.expected) {
        log::error("unsealed: the enemy name list's loader does not match this build's code");
        return false;
    }

    if !image::divert(base, site.head, site.expected, &stub(base, site)) {
        log::error("unsealed: the enemy name list's loader could not be patched");
        return false;
    }

    true
}

#[cfg(target_arch = "x86_64")]
fn stub(base: usize, site: &Site) -> Vec<u8> {
    [
        &[0x48, 0x8b, 0x85, 0xb0, 0xfb, 0xff, 0xff, 0x48, 0x05][..],
        &site.end.to_le_bytes(),
        &[0x49, 0x39, 0xc7, 0x73, 0x24, 0x48, 0x89, 0xdf, 0x48, 0xb8],
        &((base + site.read) as u64).to_le_bytes(),
        &[0xff, 0xd0, 0x84, 0xc0, 0x74, 0x11, 0x4c, 0x89, 0xf7],
        &image::jump(base + site.resume),
        &image::jump(base + site.done),
    ]
    .concat()
}

#[cfg(target_arch = "x86")]
fn stub(base: usize, site: &Site) -> Vec<u8> {
    [
        &[0x8b, 0x45, 0x08, 0x05][..],
        &site.end.to_le_bytes(),
        &[0x39, 0xc6, 0x73, 0x1a, 0x8d, 0x85, 0xf8, 0xfe, 0xff, 0xff, 0x89, 0x04, 0x24, 0xb8],
        &((base + site.read) as u32).to_le_bytes(),
        &[0xff, 0xd0, 0x84, 0xc0, 0x74, 0x06],
        &image::jump(base + site.resume),
        &image::jump(base + site.done),
    ]
    .concat()
}

#[cfg(target_arch = "aarch64")]
fn stub(base: usize, site: &Site) -> Vec<u8> {
    [
        words(&[
            0x9140_0388 | (((site.end >> 12) & 0xfff) << 10),
            0x9100_0108 | ((site.end & 0xfff) << 10),
            0xeb08_027f,
            0x5400_01a2,
            0x9109_a3e0,
            0x5800_0070,
            0xd63f_0200,
            0x1400_0003,
        ]),
        ((base + site.read) as u64).to_le_bytes().to_vec(),
        words(&[0x3600_00c0, 0xd102_43a8]),
        image::jump(base + site.resume),
        image::jump(base + site.done),
    ]
    .concat()
}

#[cfg(target_arch = "arm")]
fn stub(base: usize, site: &Site) -> Vec<u8> {
    let wide = |opcode: u32, half: u32| opcode | ((half >> 12) << 16) | (half & 0xfff);

    [
        words(&[
            0xe59d_0000,
            wide(0xe300_1000, site.end & 0xffff),
            wide(0xe340_1000, site.end >> 16),
            0xe080_0001,
            0xe156_0000,
            0x2a00_0008,
            0xe1a0_0004,
            0xe59f_c004,
            0xe12f_ff3c,
            0xea00_0000,
        ]),
        ((base + site.read) as u32).to_le_bytes().to_vec(),
        words(&[0xe350_0000, 0x0a00_0001]),
        image::jump(base + site.resume),
        image::jump(base + site.done),
    ]
    .concat()
}

#[cfg(any(target_arch = "aarch64", target_arch = "arm"))]
fn words(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|word| word.to_le_bytes()).collect()
}
