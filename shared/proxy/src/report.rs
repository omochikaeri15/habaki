use std::sync::{
    Mutex, PoisonError,
    atomic::{AtomicBool, Ordering},
};

struct Skipped {
    entries: Vec<String>,
    shown: usize,
}

static SKIPPED: Mutex<Skipped> = Mutex::new(Skipped { entries: Vec::new(), shown: 0 });
static WAITING: AtomicBool = AtomicBool::new(false);

pub fn skipped(file: &str, line: usize, reason: &str) {
    let entry = format!("{file} line {line}: {reason}");
    let mut skipped = SKIPPED.lock().unwrap_or_else(PoisonError::into_inner);
    if !skipped.entries.contains(&entry) {
        skipped.entries.push(entry);
        WAITING.store(true, Ordering::Release);
    }
}

pub fn waiting() -> bool {
    WAITING.load(Ordering::Acquire)
}

pub fn take<T>(read: impl FnOnce(&[String]) -> T) -> T {
    let mut skipped = SKIPPED.lock().unwrap_or_else(PoisonError::into_inner);
    let from = skipped.shown;
    skipped.shown = skipped.entries.len();
    WAITING.store(false, Ordering::Release);
    read(&skipped.entries[from..])
}

#[cfg(test)]
mod tests {
    use super::{skipped, take, waiting};

    // Files are read again and again, so the same bad line arrives many times; it is handed out once.
    #[test]
    fn hands_each_message_out_once() {
        skipped("a.tsv", 3, "could not be read");
        skipped("a.tsv", 3, "could not be read");
        skipped("a.tsv", 7, "could not be read");
        assert!(waiting());
        assert_eq!(take(<[String]>::to_vec), ["a.tsv line 3: could not be read", "a.tsv line 7: could not be read"]);
        assert!(!waiting());

        skipped("a.tsv", 3, "could not be read");
        assert!(!waiting());
        assert!(take(<[String]>::is_empty));

        skipped("b.tsv", 1, "could not be read");
        assert!(waiting());
        assert_eq!(take(<[String]>::to_vec), ["b.tsv line 1: could not be read"]);
    }
}
