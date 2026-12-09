use std::{cmp::Ordering, mem, ptr};

use proxy::cxx::Text;

const WORD: usize = size_of::<usize>();
pub(crate) const CALL_SLOT: usize = 6 * WORD;
const DESTROY: usize = 4;
const DESTROY_DEALLOCATE: usize = 5;
const ROOT: usize = WORD;
const LEFT: usize = 0;
const RIGHT: usize = WORD;
const KEY: usize = 4 * WORD;
const VALUE: usize = 7 * WORD;
const DEPTH: usize = 64;

type Release = unsafe extern "C" fn(*mut Function);

#[repr(C)]
pub(crate) struct Function {
    pub(crate) buffer: [usize; 4],
    pub(crate) call: *mut Function,
}

impl Function {
    pub(crate) fn release(&mut self) {
        let call = self.call;

        let (target, slot) = match call {
            _ if call.is_null() => return,
            _ if ptr::eq(call, self) => (call, DESTROY),
            _ => (call, DESTROY_DEALLOCATE),
        };

        let release = unsafe { mem::transmute::<usize, Release>(*target.cast::<*const usize>().read().add(slot)) };
        unsafe { release(target) };
    }
}

pub(crate) fn localized(map: usize, key: &[u8]) -> Option<*const Text> {
    let mut node = unsafe { ((map + ROOT) as *const usize).read() };

    for _ in 0..DEPTH {
        if node == 0 {
            return None;
        }
        let name = unsafe { &*((node + KEY) as *const Text) }.bytes();
        let side = match key.cmp(name) {
            Ordering::Less => LEFT,
            Ordering::Greater => RIGHT,
            Ordering::Equal => return Some((node + VALUE) as *const Text),
        };
        node = unsafe { ((node + side) as *const usize).read() };
    }

    None
}
