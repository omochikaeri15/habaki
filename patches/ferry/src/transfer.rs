use std::{
    borrow::Cow,
    ffi::{CStr, c_void},
    mem, ptr,
    sync::{
        Mutex, MutexGuard, OnceLock, PoisonError,
        atomic::{AtomicBool, AtomicPtr, Ordering},
    },
};

use proxy::{
    Build, dispatch, image,
    jni::{CALL_VOID_METHOD_V, Env, Method, Object, Shared, Vm},
    log, original, packs, save,
    varargs::{Arg, Args, Raw},
};

use super::{
    check::{self, Rules, Verdict},
    page::{self, Pictures},
    picker::{self, Picked, Picker},
    storage::{self, FILE_UNREADABLE, NOT_A_SAVE, Storage},
    switches,
    table::{self, Addresses, Close},
};

const ACTIVITY: &CStr = c"jp/co/ponos/battlecats/MyActivity";
const TRANSFER: &str = "file:///android_asset/kisyuhen_00_top_";
const SCHEME: &str = "ferry://";
const HEADER: &str = "img_friend02.png";
const FOOTER: &str = "img_friend03.png";
const FRAME: i32 = 64;
const EXPORT_CANCELLED: &str = "Export cancelled";
const IMPORT_CANCELLED: &str = "Import cancelled";
const PICKER_UNREADABLE: &str = "The file picker's answer couldn't be read";
const FOREIGN: &str = "This save is from another region";
const OLDER: &str = "This save is too old";
const PICK_AGAIN: &str = "Pick the save again";
const NEWER_BACKUP: &str = "This backup is from a newer version of the game";
const NOT_CLOSED: &str = "The page couldn't close itself";
const CLOSE_PICTURE: &str = "cancel.png";
const BACK_PICTURE: &str = "back.png";
const TRANSFER_MODE: i32 = 7;
const NO_MODE: i32 = -1;

type CallVoidMethodV = unsafe extern "C" fn(*mut c_void, Object, Method, Raw);
type OnButton = unsafe extern "C" fn(*mut c_void, Object, i32);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Export,
    Import,
}

#[derive(Clone, Copy)]
enum Step {
    Idle,
    Picking(Kind),
    Fallback(Kind),
    Confirmed,
    Restoring,
    Main,
    Closing,
}

enum Feedback {
    Status(Cow<'static, str>),
    Newer(i32),
}

struct Java {
    set_url: Shared,
    eval: Shared,
    delete_view: Shared,
    button_image: Shared,
    press: OnButton,
    mode: usize,
    picker: Option<Picker>,
    storage: Storage,
    rules: &'static Rules,
}

struct Page {
    handle: Option<i32>,
    activity: Option<Shared>,
    step: Step,
    held: Option<Vec<u8>>,
    close: Option<i32>,
    back: Option<i32>,
}

static JAVA: OnceLock<Java> = OnceLock::new();
static PICTURES: OnceLock<Pictures> = OnceLock::new();
static PAGE: Mutex<Page> = Mutex::new(Page { handle: None, activity: None, step: Step::Idle, held: None, close: None, back: None });
static HOOKED: AtomicBool = AtomicBool::new(false);
static ORIGINAL: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());

pub(crate) fn install(build: &Build, vm: *mut c_void) -> bool {
    let Some(at) = table::find(build.id) else {
        log::error("ferry: no addresses for this build");
        return false;
    };

    let Some(base) = image::base() else {
        log::error("ferry: the game library's base could not be found");
        return false;
    };

    if !image::holds(base, at.check, at.head) {
        log::error("ferry: the data transfer button's network check does not match this build");
        return false;
    }

    if !closes(base, &at.close) {
        log::error("ferry: the game's web page close does not match this build");
        return false;
    }

    let Some(env) = Vm::new(vm).env() else {
        log::error("ferry: no JNI environment while loading");
        return false;
    };

    if !env.push_frame(FRAME) {
        log::error("ferry: no room for local references while loading");
        return false;
    }
    let java = resolve(env, at, base);
    env.pop_frame();

    let Some(java) = java else {
        log::error("ferry: the game's or Android's classes the patch needs could not be resolved");
        return false;
    };

    if java.picker.is_none() {
        log::warn("ferry: the file picker's names do not match this build; exports go to Download, or before Android 10 to the game's folder in Android/data, and imports come from that folder");
    }

    if !save::install(build) {
        log::warn("ferry: the game cannot be saved on demand; an export takes the save as the game last wrote it");
    }

    if JAVA.set(java).is_err() {
        log::error("ferry: installed twice");
        return false;
    }

    if !dispatch::filter(filter) || !dispatch::before_frame(frame) {
        log::error("ferry: the page's buttons cannot be answered");
        return false;
    }

    if !image::patch(base, at.check, at.answer) {
        log::error("ferry: the data transfer button's network check could not be answered");
        return false;
    }

    packs::install(build);

    log::info("ferry: the data transfer button opens the save page");
    true
}

pub(crate) fn reason(env: Env) -> String {
    env.failure().unwrap_or_else(|| String::from("no Java exception"))
}

pub(crate) fn failed(env: Env, what: &str) {
    log::warn(&format!("ferry: {what} ({})", reason(env)));
}

pub(crate) fn needed<T>(env: Env, what: &str, value: Option<T>) -> Option<T> {
    if value.is_none() {
        log::warn(&format!("ferry: {what} is missing ({})", reason(env)));
    }
    value
}

fn closes(base: usize, close: &Close) -> bool {
    let slot = unsafe { ((base + close.slot) as *const usize).read() };
    image::holds(base, close.getter, close.getter_head) && image::holds(base, close.handler, close.handler_head) && slot == base + close.handler
}

fn resolve(env: Env, at: &Addresses, base: usize) -> Option<Java> {
    let activity = needed(env, "the game's activity class", env.find_class(ACTIVITY))?;
    let method = |name: &CStr, signature: &CStr| needed(env, &format!("method {}", name.to_string_lossy()), env.method(activity, name, signature)).map(Shared);
    let press = needed(env, "the game's button press", original(c"Java_jp_co_ponos_battlecats_MyActivity_onButtonClick"))?;

    Some(Java {
        set_url: method(c"setWebViewUrl", c"(ILjava/lang/String;)V")?,
        eval: method(c"evalWebView", c"(ILjava/lang/String;)V")?,
        delete_view: method(c"deleteView", c"(I)V")?,
        button_image: method(c"setButtonImage", c"(ILjava/lang/String;)V")?,
        press: unsafe { mem::transmute::<*mut c_void, OnButton>(press.as_ptr()) },
        mode: base + at.close.app + at.close.mode,
        picker: picker::resolve(env, at.dex),
        storage: storage::resolve(env)?,
        rules: at.rules,
    })
}

fn page() -> MutexGuard<'static, Page> {
    PAGE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn activity() -> Option<Object> {
    page().activity.map(|activity| activity.0)
}

fn frame(env: Env, class: Object) {
    if !HOOKED.swap(true, Ordering::AcqRel) && !env.swap(CALL_VOID_METHOD_V, void_v as CallVoidMethodV as *const c_void, &ORIGINAL) {
        log::error("ferry: the game's page loads cannot be watched; the data transfer button shows the game's own page");
    }

    let step = page().step;
    if matches!(step, Step::Idle) {
        return;
    }

    let (Some(java), Some(activity)) = (JAVA.get(), activity()) else {
        return;
    };

    if !env.push_frame(FRAME) {
        log::error("ferry: no room for local references while answering the page");
        return;
    }

    let feedback = match step {
        Step::Picking(kind) => java.picker.as_ref().and_then(|picker| picker.take(env, activity)).map(|picked| {
            page().step = Step::Idle;
            finish(env, java, activity, kind, picked)
        }),
        Step::Fallback(kind) => {
            page().step = Step::Idle;
            Some(match kind {
                Kind::Export => Feedback::Status(java.storage.export_unpicked(env, activity, java.rules)),
                Kind::Import => match java.storage.read_folder(env, activity) {
                    Ok(bytes) => judge(env, java, activity, bytes),
                    Err(text) => Feedback::Status(text),
                },
            })
        }
        Step::Confirmed => {
            page().step = Step::Idle;
            Some(anyway(env, java, activity))
        }
        Step::Restoring => {
            page().step = Step::Idle;
            Some(restore(env, java, activity))
        }
        Step::Main => {
            {
                let mut page = page();
                page.step = Step::Idle;
                page.held = None;
            }
            if !load(env, java, activity, &main_page(env, java, activity)) {
                failed(env, "the save page could not be loaded again");
            }
            None
        }
        Step::Closing => {
            page().step = Step::Idle;
            (!close(env, java, class)).then_some(Feedback::Status(Cow::Borrowed(NOT_CLOSED)))
        }
        Step::Idle => None,
    };

    match feedback {
        Some(Feedback::Status(text)) => tell(env, java, activity, &page::status(&text), &text),
        Some(Feedback::Newer(version)) => {
            let text = format!("This save is from a newer version ({})", shown(version));
            let note = format!("Import anyway marks it as {} so this game opens it, and anything only the newer version knows may be lost", shown(*java.rules.versions.end()));
            log::info(&format!("ferry: {text}"));
            if !load(env, java, activity, &page::warning(pictures(env, java, activity), &text, &note)) {
                failed(env, "the newer-version page could not be loaded");
            }
        }
        None => {}
    }

    env.pop_frame();
}

fn finish(env: Env, java: &Java, activity: Object, kind: Kind, picked: Picked) -> Feedback {
    match (picked, kind) {
        (Picked::Cancelled, Kind::Export) => Feedback::Status(Cow::Borrowed(EXPORT_CANCELLED)),
        (Picked::Cancelled, Kind::Import) => Feedback::Status(Cow::Borrowed(IMPORT_CANCELLED)),
        (Picked::Unreadable, _) => Feedback::Status(Cow::Borrowed(PICKER_UNREADABLE)),
        (Picked::Document(document), Kind::Export) => Feedback::Status(java.storage.export(env, activity, document, java.rules)),
        (Picked::Document(document), Kind::Import) => match java.storage.read_document(env, activity, document) {
            Ok(bytes) => judge(env, java, activity, bytes),
            Err(text) => Feedback::Status(Cow::Borrowed(text)),
        },
    }
}

fn judge(env: Env, java: &Java, activity: Object, bytes: Vec<u8>) -> Feedback {
    let refusal = match check::verify(&bytes, java.rules) {
        Verdict::Valid => return Feedback::Status(java.storage.apply(env, activity, &bytes, java.rules)),
        Verdict::Newer(version) => {
            log::info(&format!("ferry: the chosen save is from version {version}; it waits for Import anyway"));
            page().held = Some(bytes);
            return Feedback::Newer(version);
        }
        Verdict::Foreign => FOREIGN,
        Verdict::Older => OLDER,
        Verdict::Unknown => NOT_A_SAVE,
    };

    log::info(&format!("ferry: an import was refused: {refusal}"));
    Feedback::Status(Cow::Borrowed(refusal))
}

fn anyway(env: Env, java: &Java, activity: Object) -> Feedback {
    let Some(bytes) = page().held.take() else {
        return Feedback::Status(Cow::Borrowed(PICK_AGAIN));
    };

    match check::lowered(&bytes, java.rules) {
        Some(restamped) => {
            log::info(&format!("ferry: a newer save is imported as version {}", java.rules.versions.end()));
            Feedback::Status(java.storage.apply(env, activity, &restamped, java.rules))
        }
        None => Feedback::Status(Cow::Borrowed(FILE_UNREADABLE)),
    }
}

fn restore(env: Env, java: &Java, activity: Object) -> Feedback {
    let bytes = match java.storage.backup(env, activity) {
        Ok(bytes) => bytes,
        Err(text) => return Feedback::Status(Cow::Borrowed(text)),
    };

    let refusal = match check::verify(&bytes, java.rules) {
        Verdict::Valid => return Feedback::Status(java.storage.restore(env, activity, &bytes, java.rules)),
        Verdict::Newer(_) => NEWER_BACKUP,
        Verdict::Foreign => FOREIGN,
        Verdict::Older => OLDER,
        Verdict::Unknown => NOT_A_SAVE,
    };

    log::info(&format!("ferry: a restore was refused: {refusal}"));
    Feedback::Status(Cow::Borrowed(refusal))
}

fn close(env: Env, java: &Java, class: Object) -> bool {
    let button = {
        let page = page();
        page.close.or(page.back)
    };

    let Some(button) = button else {
        log::warn("ferry: the page's close button was never seen, so the page stays open");
        return false;
    };

    let mode = java.mode as *mut i32;
    if unsafe { mode.read_volatile() } == TRANSFER_MODE {
        unsafe { mode.write_volatile(NO_MODE) };
    }

    log::info(&format!("ferry: the page is closed through the game's own close button ({button})"));
    unsafe { (java.press)(env.raw(), class, button) };
    true
}

fn shown(version: i32) -> String {
    format!("{}.{}.{}", version / 10_000, version / 100 % 100, version % 100)
}

fn filter(env: Env, _: i32, url: &str) -> bool {
    let Some(action) = url.strip_prefix(SCHEME) else {
        return false;
    };

    match action.trim_end_matches('/') {
        "export" => begin(env, Kind::Export),
        "import" => begin(env, Kind::Import),
        "anyway" => confirm(),
        "restore" => recover(),
        "main" => home(),
        "close" => leave(),
        other => log::warn(&format!("ferry: the page asked for {other}, which it does not offer")),
    }
    true
}

fn confirm() {
    let mut page = page();
    if matches!(page.step, Step::Idle) {
        page.step = Step::Confirmed;
    }
}

fn recover() {
    let mut page = page();
    if matches!(page.step, Step::Idle | Step::Picking(_)) {
        page.step = Step::Restoring;
        page.held = None;
    }
}

fn home() {
    let mut page = page();
    if matches!(page.step, Step::Idle | Step::Picking(_)) {
        page.step = Step::Main;
        page.held = None;
    }
}

fn leave() {
    let mut page = page();
    if !matches!(page.step, Step::Fallback(_) | Step::Confirmed | Step::Restoring | Step::Main) {
        page.step = Step::Closing;
        page.held = None;
    }
}

fn begin(env: Env, kind: Kind) {
    let Some(java) = JAVA.get() else {
        return;
    };

    let Some(activity) = activity() else {
        log::warn("ferry: a page button was pressed before the page was seen");
        return;
    };

    {
        let mut page = page();
        if matches!(page.step, Step::Fallback(_) | Step::Confirmed | Step::Restoring | Step::Main | Step::Closing) {
            return;
        }
        page.held = None;
    }

    if !env.push_frame(FRAME) {
        log::error("ferry: no room for local references while opening the file picker");
        return;
    }
    let picking = java.picker.as_ref().is_some_and(|picker| picker.start(env, activity, kind));
    env.pop_frame();

    page().step = if picking { Step::Picking(kind) } else { Step::Fallback(kind) };
}

fn tell(env: Env, java: &Java, activity: Object, script: &str, text: &str) {
    log::info(&format!("ferry: {text}"));

    let Some(handle) = page().handle else {
        return;
    };

    let script = env.string(script);
    if script.is_null() || !env.call_void_v(activity, java.eval.0, &[Arg::Int(handle), Arg::Object(script)]) {
        failed(env, "the page's status line could not be updated");
    }
    env.delete_local(script);
}

fn replace(env: Env, java: &Java, activity: Object, mut args: Args) -> bool {
    let (handle, url) = unsafe { (args.int(), args.object()) };
    if !env.read_string(url).is_some_and(|url| url.starts_with(TRANSFER)) {
        return false;
    }

    if !switches::page() {
        log::info("ferry: the save page is off in transfer.tsv; the game's own data transfer page loads");
        return false;
    }

    remember(env, activity, handle);

    let shown = load(env, java, activity, &main_page(env, java, activity));
    if shown {
        log::info(&format!("ferry: the data transfer page is replaced in WebView {handle}"));
    } else {
        failed(env, "the save page could not be loaded; the game's own page loads instead");
    }
    shown
}

fn pictures(env: Env, java: &Java, activity: Object) -> &'static Pictures {
    PICTURES.get_or_init(|| Pictures { header: java.storage.picture(env, activity, HEADER), footer: java.storage.picture(env, activity, FOOTER) })
}

fn main_page(env: Env, java: &Java, activity: Object) -> String {
    let fallback = java.picker.is_none().then(|| (java.storage.destination(env, activity), java.storage.location(env, activity)));
    let restorable = java.storage.has_backup(env, activity);
    page::document(pictures(env, java, activity), fallback.as_ref().map(|(exports, imports)| (exports.as_str(), imports.as_str())), restorable)
}

fn load(env: Env, java: &Java, activity: Object, url: &str) -> bool {
    let Some(handle) = page().handle else {
        return false;
    };

    let document = env.string(url);
    let loaded = !document.is_null() && env.call_void_v(activity, java.set_url.0, &[Arg::Int(handle), Arg::Object(document)]);
    env.delete_local(document);
    loaded
}

fn remember(env: Env, activity: Object, handle: i32) {
    let mut page = page();
    page.handle = Some(handle);
    page.held = None;

    if page.activity.is_some_and(|known| env.same(known.0, activity)) {
        return;
    }

    let Some(global) = env.global(activity) else {
        failed(env, "the game's activity could not be kept; the page's buttons do nothing");
        return;
    };

    if let Some(old) = page.activity.replace(global) {
        env.delete_global(old.0);
    }
}

fn pictured(env: Env, mut args: Args) {
    let (handle, picture) = unsafe { (args.int(), args.object()) };
    let Some(picture) = env.read_string(picture) else {
        return;
    };

    let mut page = page();
    if picture.ends_with(CLOSE_PICTURE) {
        page.close = Some(handle);
    } else if picture.ends_with(BACK_PICTURE) {
        page.back = Some(handle);
    }
}

fn closed(handle: i32) {
    let mut page = page();
    if page.handle == Some(handle) {
        page.handle = None;
        page.held = None;
    }
}

unsafe extern "C" fn void_v(raw: *mut c_void, object: Object, method: Method, args: Raw) {
    if !method.is_null()
        && let Some(java) = JAVA.get()
    {
        if method == java.set_url.0 && replace(Env::new(raw), java, object, unsafe { Args::new(args) }) {
            return;
        }
        if method == java.delete_view.0 {
            closed(unsafe { Args::new(args).int() });
        }
        if method == java.button_image.0 {
            pictured(Env::new(raw), unsafe { Args::new(args) });
        }
    }

    let original = unsafe { mem::transmute::<*mut c_void, CallVoidMethodV>(ORIGINAL.load(Ordering::Acquire)) };
    unsafe { original(raw, object, method, args) }
}
