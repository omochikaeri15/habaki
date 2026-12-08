use std::{cmp::Ordering, ffi::c_void, mem, sync::OnceLock};

use proxy::{Build, image, log};

const ROWS: usize = 275;
const ROW: usize = 0x40;
const CATEGORY: usize = 0x24;
const INDEX: usize = 0x28;
const TECH: i32 = 2;
const TECHS: i32 = 10;
const SLOTS: usize = 128;
const CELL: usize = 8;
const WORD: usize = size_of::<usize>();
const KEY: usize = 3 * WORD + 4;
const HELD: usize = KEY + 4;

struct Addresses {
    build: &'static str,
    grant: usize,
    grant_head: [u8; 16],
    prologue: usize,
    encode: usize,
    encode_head: [u8; 16],
    app: usize,
    table: usize,
    ids: usize,
    kinds: usize,
    capacity: usize,
    held: usize,
}

const TABLE: &[Addresses] = &[
    Addresses {
        build: "11b681f0f4ade956a112e09769917aed4d6c2b0e",
        grant: 0x64_d9b0,
        grant_head: [0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x53, 0x50, 0x89, 0xd3],
        prologue: 14,
        encode: 0x4f_7ae0,
        encode_head: [0x55, 0x48, 0x89, 0xe5, 0x53, 0x48, 0x81, 0xec, 0xa8, 0x13, 0x00, 0x00, 0x48, 0x89, 0xfb, 0x64],
        app: 0xc4_1340,
        table: 0x39_2280,
        ids: 0x33_5840,
        kinds: 0x33_5c40,
        capacity: 0x3210,
        held: 0x10c0,
    },
    Addresses {
        build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a",
        grant: 0x60_cd94,
        grant_head: [0xfd, 0x7b, 0xbc, 0xa9, 0xf7, 0x0b, 0x00, 0xf9, 0xf6, 0x57, 0x02, 0xa9, 0xf4, 0x4f, 0x03, 0xa9],
        prologue: 16,
        encode: 0x4d_cde0,
        encode_head: [0xfd, 0x7b, 0xbd, 0xa9, 0xfc, 0x0b, 0x00, 0xf9, 0xf4, 0x4f, 0x02, 0xa9, 0xfd, 0x03, 0x00, 0x91],
        app: 0xb7_2950,
        table: 0x39_2280,
        ids: 0x33_5840,
        kinds: 0x33_5c40,
        capacity: 0x3210,
        held: 0x10c0,
    },
    Addresses {
        build: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e",
        grant: 0x50_2ca0,
        grant_head: [0xf0, 0x4b, 0x2d, 0xe9, 0x18, 0xb0, 0x8d, 0xe2, 0x02, 0x90, 0xa0, 0xe1, 0x01, 0x50, 0xa0, 0xe1],
        prologue: 8,
        encode: 0x3b_599c,
        encode_head: [0xf0, 0x48, 0x2d, 0xe9, 0x10, 0xb0, 0x8d, 0xe2, 0x76, 0xdf, 0x4d, 0xe2, 0x02, 0xdb, 0x4d, 0xe2],
        app: 0xa6_dde0,
        table: 0x32_4708,
        ids: 0x2c_8308,
        kinds: 0x2c_8708,
        capacity: 0x2150,
        held: 0xba0,
    },
    Addresses {
        build: "5dceb1d1188b0bede090e70987aa823161a08844",
        grant: 0x61_1990,
        grant_head: [0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x83, 0xec, 0x0c, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x5b, 0x81],
        prologue: 6,
        encode: 0x49_da00,
        encode_head: [0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x81, 0xec, 0xec, 0x09, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00],
        app: 0xc5_ca80,
        table: 0x32_4694,
        ids: 0x2c_8298,
        kinds: 0x2c_8698,
        capacity: 0x20f8,
        held: 0xb78,
    },
];

type Grant = unsafe extern "C" fn(i32, i32, u32, *mut c_void);
type Encode = unsafe extern "C" fn(*mut u8);

struct Game {
    original: Grant,
    encode: Encode,
    table: usize,
    ids: usize,
    kinds: usize,
    capacity: usize,
    held: usize,
}

static GAME: OnceLock<Game> = OnceLock::new();

pub(crate) fn install(build: &Build, _: *mut c_void) -> bool {
    let Some(at) = TABLE.iter().find(|at| at.build == build.id) else {
        log::error("salvage: no addresses for this build; dropped Tech stays lost");
        return false;
    };

    let Some(base) = image::base() else {
        log::error("salvage: the game library's base could not be found; dropped Tech stays lost");
        return false;
    };

    if !image::holds(base, at.encode, &at.encode_head) {
        log::error("salvage: the game's storage code does not match; dropped Tech stays lost");
        return false;
    }

    let Some(trampoline) = image::hook(base, at.grant, &at.grant_head, at.prologue, grant as Grant as usize) else {
        log::error("salvage: the game's item grant does not match; dropped Tech stays lost");
        return false;
    };

    let app = base + at.app;
    let game = Game {
        original: unsafe { mem::transmute::<usize, Grant>(trampoline) },
        encode: unsafe { mem::transmute::<usize, Encode>(base + at.encode) },
        table: app + at.table,
        ids: app + at.ids,
        kinds: app + at.kinds,
        capacity: app + at.capacity,
        held: app + at.held,
    };

    if GAME.set(game).is_err() {
        log::error("salvage: set up twice; dropped Tech stays lost");
        return false;
    }

    true
}

unsafe extern "C" fn grant(row: i32, amount: i32, flag: u32, app: *mut c_void) {
    let Some(game) = GAME.get() else {
        log::error("salvage: an item grant arrived before the patch was ready and was dropped");
        return;
    };

    match tech(game, row) {
        Some(tech) => {
            show_held(game, row, tech);
            store(game, tech, amount);
        }
        None => unsafe { (game.original)(row, amount, flag, app) },
    }
}

fn tech(game: &Game, row: i32) -> Option<i32> {
    let row = usize::try_from(row).ok().filter(|row| *row < ROWS)?;
    let entry = game.table + row * ROW;
    let read = |offset: usize| unsafe { ((entry + offset) as *const i32).read() };

    (read(CATEGORY) == TECH).then(|| read(INDEX)).filter(|index| (0..TECHS).contains(index))
}

fn store(game: &Game, tech: i32, amount: i32) {
    let capacity = usize::try_from(unsafe { (game.capacity as *const i32).read() }).map_or(0, |capacity| capacity.min(SLOTS));

    for _ in 0..amount.max(0) {
        let occupied = (0..SLOTS).filter(|slot| decode(game.kinds + slot * CELL) > 0).count();
        let free = (0..SLOTS).find(|slot| decode(game.kinds + slot * CELL) == 0);

        let Some(slot) = free.filter(|_| occupied < capacity) else {
            log::warn("salvage: the Cat Storage is full, so a dropped Tech item is lost");
            return;
        };

        write(game, game.ids + slot * CELL, tech);
        write(game, game.kinds + slot * CELL, TECH);
        log::info(&format!("salvage: a dropped Tech item ({tech}) went to Cat Storage slot {slot}"));
    }
}

fn show_held(game: &Game, row: i32, tech: i32) {
    let held = (0..SLOTS).filter(|slot| decode(game.kinds + slot * CELL) == TECH && decode(game.ids + slot * CELL) == tech).count();
    let mut node = unsafe { ((game.held + WORD) as *const usize).read() };

    while node != 0 {
        node = match row.cmp(&unsafe { ((node + KEY) as *const i32).read() }) {
            Ordering::Less => unsafe { (node as *const usize).read() },
            Ordering::Greater => unsafe { ((node + WORD) as *const usize).read() },
            Ordering::Equal => {
                unsafe { ((node + HELD) as *mut i32).write(i32::try_from(held).unwrap_or(i32::MAX)) };
                return;
            }
        };
    }
}

fn decode(cell: usize) -> i32 {
    let bytes = unsafe { (cell as *const [u8; CELL]).read() };
    i32::from_le_bytes([bytes[0] ^ bytes[7], bytes[1] ^ bytes[6], bytes[2] ^ bytes[5], bytes[3] ^ bytes[4]])
}

fn write(game: &Game, cell: usize, value: i32) {
    unsafe { (cell as *mut [u8; 4]).write(value.to_le_bytes()) };
    unsafe { (game.encode)(cell as *mut u8) };
}
