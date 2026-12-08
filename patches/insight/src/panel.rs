use std::{
    cmp::Ordering,
    ffi::c_void,
    mem,
    sync::{
        OnceLock,
        atomic::{self, AtomicBool},
    },
};

use proxy::{Build, image, log};

const WORD: usize = size_of::<usize>();
const ROOT: usize = WORD;
const KEY: usize = 3 * WORD + 4;
const VALUE: usize = KEY + 4;
const ROW: usize = 3 * WORD;
const CELL: usize = size_of::<i32>();
const ICONS: usize = 0x58;
const GROUP: usize = 1;
const WIDE: i32 = 0;
const CUT: usize = 1;
const COMMON: i32 = 10;
const WITCH: usize = 0xd;
const EVA: usize = 0xe;
const CAT: i32 = 0;
const TALENTS: i32 = 1;
const LEFT: i32 = -0x18a;
const STEP: i32 = 0x2b;

struct Addresses {
    build: &'static str,
    panel: usize,
    head: &'static [u8],
    prologue: usize,
    witch: usize,
    eva: usize,
    context: usize,
    cut: usize,
    app: usize,
    abilities: usize,
    traits: usize,
    effects: usize,
    attributes: usize,
}

const TABLE: &[Addresses] = &[
    Addresses {
        build: "11b681f0f4ade956a112e09769917aed4d6c2b0e",
        panel: 0x5f_6350,
        head: &[0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x53, 0x48, 0x81, 0xec, 0xc8, 0x00, 0x00, 0x00],
        prologue: 20,
        witch: 0xa8_af50,
        eva: 0xa8_b000,
        context: 0x36_2ee0,
        cut: 0x36_47c0,
        app: 0xc4_1340,
        abilities: 0x43_1b40,
        traits: 0x43_1b28,
        effects: 0x3c_51a0,
        attributes: 0x3c_51b8,
    },
    Addresses {
        build: "d0fb41f0a8376c57634dbbff78be8b20b74af34a",
        panel: 0x5b_f828,
        head: &[0xff, 0x83, 0x04, 0xd1, 0xfd, 0x7b, 0x0c, 0xa9, 0xfc, 0x6f, 0x0d, 0xa9, 0xfa, 0x67, 0x0e, 0xa9],
        prologue: 16,
        witch: 0x9c_e340,
        eva: 0x9c_e400,
        context: 0x36_0fd4,
        cut: 0x36_26fc,
        app: 0xb7_2950,
        abilities: 0x43_1b40,
        traits: 0x43_1b28,
        effects: 0x3c_51a0,
        attributes: 0x3c_51b8,
    },
    Addresses {
        build: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e",
        panel: 0x4a_f048,
        head: &[0xf0, 0x4f, 0x2d, 0xe9, 0x1c, 0xb0, 0x8d, 0xe2, 0x6c, 0xd0, 0x4d, 0xe2, 0x28, 0x30, 0x8d, 0xe5],
        prologue: 8,
        witch: 0x93_1f4c,
        eva: 0x93_1ff4,
        context: 0x21_fc20,
        cut: 0x22_172c,
        app: 0xa6_dde0,
        abilities: 0x39_13a0,
        traits: 0x39_1394,
        effects: 0x35_5ad8,
        attributes: 0x35_5ae4,
    },
    Addresses {
        build: "5dceb1d1188b0bede090e70987aa823161a08844",
        panel: 0x5b_18e0,
        head: &[0x55, 0x89, 0xe5, 0x53, 0x57, 0x56, 0x81, 0xec, 0x8c, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00],
        prologue: 6,
        witch: 0xaa_ff40,
        eva: 0xaa_ffe0,
        context: 0x2e_f8e0,
        cut: 0x2f_1400,
        app: 0xc5_ca80,
        abilities: 0x39_12f4,
        traits: 0x39_12e8,
        effects: 0x35_5a58,
        attributes: 0x35_5a64,
    },
];

type Panel = unsafe extern "C" fn(i32, i32, *const *const c_void, *const c_void, *const c_void, *const c_void, *const c_void, i32, i32);
type Targets = unsafe extern "C" fn(i32, i32, i32, i32) -> u8;
type Context = unsafe extern "C" fn() -> *mut c_void;
type Cut = unsafe extern "C" fn(*mut c_void, *const c_void, i32, i32, i32);

struct Game {
    original: Panel,
    targets: [(usize, Targets); 2],
    context: Context,
    cut: Cut,
    abilities: usize,
    traits: usize,
    effects: usize,
    attributes: usize,
}

static GAME: OnceLock<Game> = OnceLock::new();
static CUTLESS: AtomicBool = AtomicBool::new(false);

pub(crate) fn install(build: &Build, _: *mut c_void) -> bool {
    let Some(at) = TABLE.iter().find(|at| at.build == build.id) else {
        log::error("insight: no addresses for this build; the info panel stays as it is");
        return false;
    };

    let Some(base) = image::base() else {
        log::error("insight: the game library's base could not be found; the info panel stays as it is");
        return false;
    };

    let Some(trampoline) = image::hook(base, at.panel, at.head, at.prologue, panel as Panel as usize) else {
        log::error("insight: the game's info panel does not match; it stays as it is");
        return false;
    };

    let app = base + at.app;
    let targets = |offset: usize| unsafe { mem::transmute::<usize, Targets>(base + offset) };
    let game = Game {
        original: unsafe { mem::transmute::<usize, Panel>(trampoline) },
        targets: [(WITCH, targets(at.witch)), (EVA, targets(at.eva))],
        context: unsafe { mem::transmute::<usize, Context>(base + at.context) },
        cut: unsafe { mem::transmute::<usize, Cut>(base + at.cut) },
        abilities: app + at.abilities,
        traits: app + at.traits,
        effects: app + at.effects,
        attributes: app + at.attributes,
    };

    if GAME.set(game).is_err() {
        log::error("insight: set up twice; the info panel stays as it is");
        return false;
    }

    true
}

unsafe extern "C" fn panel(unit: i32, form: i32, sheet: *const *const c_void, attribute: *const c_void, effect: *const c_void, grade: *const c_void, shadow: *const c_void, x: i32, y: i32) {
    let Some(game) = GAME.get() else {
        log::error("insight: an info panel was drawn before the patch was ready and was skipped");
        return;
    };

    unsafe { (game.original)(unit, form, sheet, attribute, effect, grade, shadow, x, y) };

    let targeted = game.targets.iter().filter(|(_, targets)| unsafe { targets(CAT, unit, form, TALENTS) } != 0).map(|&(key, _)| key);
    let mut slot = 0;

    for key in targeted {
        if slot == 0 && !row_shown(game) {
            return;
        }

        let picture = unsafe { sheet.read() };
        let Some(cut) = cell(game.attributes, key, CUT).filter(|cut| *cut >= 0 && !picture.is_null()) else {
            if !CUTLESS.swap(true, atomic::Ordering::Relaxed) {
                log::warn(&format!("insight: the game's trait table has no icon for trait {key}; it is not shown"));
            }
            continue;
        };

        slot += 1;
        unsafe { (game.cut)((game.context)(), picture, x + LEFT - STEP * slot, y, cut) };
    }
}

fn row_shown(game: &Game) -> bool {
    let wide = (0..rows(game.effects).min(ICONS)).any(|icon| cell(game.effects, icon, GROUP) == Some(WIDE) && i32::try_from(icon).is_ok_and(|icon| lit(game.abilities, icon)));
    wide || (0..COMMON).all(|key| lit(game.traits, key))
}

fn rows(table: usize) -> usize {
    let (begin, end) = span(table);
    end.saturating_sub(begin) / ROW
}

fn cell(table: usize, row: usize, index: usize) -> Option<i32> {
    let (begin, _) = span(table);
    let (cells, end) = (row < rows(table)).then(|| span(begin + row * ROW))?;
    let at = cells + index * CELL;

    (cells != 0 && at + CELL <= end).then(|| unsafe { (at as *const i32).read() })
}

fn span(vector: usize) -> (usize, usize) {
    unsafe { ((vector as *const usize).read(), ((vector + WORD) as *const usize).read()) }
}

fn lit(map: usize, key: i32) -> bool {
    let mut node = unsafe { ((map + ROOT) as *const usize).read() };

    while node != 0 {
        node = match key.cmp(&unsafe { ((node + KEY) as *const i32).read() }) {
            Ordering::Less => unsafe { (node as *const usize).read() },
            Ordering::Greater => unsafe { ((node + WORD) as *const usize).read() },
            Ordering::Equal => return unsafe { ((node + VALUE) as *const u8).read() } != 0,
        };
    }

    false
}
