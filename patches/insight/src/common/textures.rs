use std::{
    ffi::CStr,
    sync::atomic::{AtomicUsize, Ordering},
};

use proxy::log;

use super::{layout::Game, strings::Text};

const FILTER: i32 = 0x2601;
const UNTRIED: usize = 0;
const MISSING: usize = 1;

pub(crate) struct Png {
    name: &'static CStr,
    missing: &'static str,
    texture: AtomicUsize,
}

impl Png {
    pub(crate) const fn new(name: &'static CStr, missing: &'static str) -> Self {
        Self { name, missing, texture: AtomicUsize::new(UNTRIED) }
    }

    pub(crate) fn get(&self, game: &Game) -> Option<usize> {
        match self.texture.load(Ordering::Acquire) {
            MISSING => None,
            UNTRIED => self.load(game),
            texture => Some(texture),
        }
    }

    fn load(&self, game: &Game) -> Option<usize> {
        if unsafe { (game.guard as *const u8).read() } & 1 == 0 {
            return None;
        }

        let (name, imgcut) = (Text::borrowed(self.name), Text::EMPTY);
        let texture = unsafe { (game.load)(game.cache, &raw const name, &raw const imgcut, FILTER) }.0[0];
        let file = self.name.to_string_lossy();

        if texture == 0 {
            log::info(&format!("insight: no {file} among the mod's files; {}", self.missing));
            self.texture.store(MISSING, Ordering::Release);
            return None;
        }

        log::info(&format!("insight: {file} drawn from the mod's files"));
        self.texture.store(texture, Ordering::Release);
        Some(texture)
    }
}
