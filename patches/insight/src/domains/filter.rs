mod buttons;
mod matching;
mod shim;

use crate::common::layout::Game;

pub(super) fn install(game: &Game) -> bool {
    buttons::install(game) && matching::install(game)
}
