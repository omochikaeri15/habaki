mod art;
mod enemies;
mod filter;
mod guide;
mod names;
mod panel;
mod talents;

use std::ffi::c_void;

use proxy::{Build, log, packs};

use crate::common::layout;

pub(crate) fn install(build: &Build, _: *mut c_void) -> bool {
    packs::install(build);

    let Some(game) = layout::install(build) else {
        return false;
    };

    let hooked = panel::install(game) && guide::install(game) && art::install(game) && filter::install(game) && talents::install(game) && enemies::install(game);
    if !hooked {
        log::error("insight: a hook could not be placed; Witch and Eva Angel may show only in part");
    }

    hooked
}
