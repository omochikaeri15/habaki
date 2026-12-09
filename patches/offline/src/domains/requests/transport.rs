use std::{
    collections::VecDeque,
    ffi::{CStr, c_void},
    mem, ptr, slice,
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicBool, AtomicI32, Ordering},
    },
    thread,
    time::Instant,
};

use proxy::{Build, apk, dispatch, jni::{Env, Method, Object, Shared, Value, Vm}, log, packs, save, varargs::Args};

use crate::{
    common::{calls, frame, prefs, screen},
    domains::{account::{self, inquiry, language}, banners::tickets, club, downloads::{bundle::{Payload, Unavailable}, downloader, verify, vfs}, mailbox::{gifts, scene}, maps, restart, services::{admob, ads, billing, firebase, network, sales}, shop, views::webview},
};

use super::{control, server::{self, Answer, Request}};

const ACTIVITY: &CStr = c"jp/co/ponos/battlecats/MyActivity";
const NEW_HTTP_REQUEST: &CStr = c"newHttpRequest";
const NEW_HTTP_REQUEST_SIGNATURE: &CStr = c"(Ljava/lang/String;Ljava/lang/String;FLjava/util/HashMap;Ljava/nio/ByteBuffer;[Ljava/lang/String;ZZ)I";
const FIRST_HANDLE: i32 = 0x4000_0000;
const CHUNK: usize = 0x10000;
const FRAME: i32 = 16;
const EMPTY_HEADERS: &str = "{}";
const REFUSED: &[u8] = br#"<?xml version="1.0" encoding="UTF-8"?><Error><Code>AccessDenied</Code><Message>Access Denied</Message></Error>"#;

type NewResponse = unsafe extern "C" fn(*mut c_void, Object, i32, i32, Object, Object, Object, u8);
type OnHeaders = unsafe extern "C" fn(*mut c_void, Object, i32, i32, Object, Object);
type OnData = unsafe extern "C" fn(*mut c_void, Object, i32, Object);
type OnFinish = unsafe extern "C" fn(*mut c_void, Object, i32, u8);

struct Game {
    vm: Vm,
    activity: Shared,
    byte_buffer: Shared,
    allocate_direct: Shared,
    map_get: Shared,
    new_response: NewResponse,
    on_headers: OnHeaders,
    on_data: OnData,
    on_finish: OnFinish,
}

struct Pending {
    handle: i32,
    url: String,
    direct: bool,
    individual: bool,
    answer: Answer,
}

static GAME: OnceLock<Game> = OnceLock::new();
static PENDING: Mutex<VecDeque<Pending>> = Mutex::new(VecDeque::new());
static HANDLE: AtomicI32 = AtomicI32::new(FIRST_HANDLE);
static PRIMED: AtomicBool = AtomicBool::new(false);

pub(crate) fn install(build: &Build, raw_vm: *mut c_void) -> bool {
    if !save::install(build) {
        log::error("offline: the schedule seed and the patch's other data cannot be kept in the save, so the patch does not run");
        return false;
    }

    let vm = Vm::new(raw_vm);

    let Some(env) = vm.env() else {
        log::error("offline: no JNIEnv during JNI_OnLoad");
        return false;
    };

    let Some((game, target)) = resolve(vm, env) else {
        log::error(&format!("offline: build {} does not have the classes or symbols the patch needs", build.id));
        return false;
    };

    firebase::silence(env);
    ads::resolve(env, game.activity.0);
    network::resolve(env, game.activity.0);
    billing::resolve(env, game.activity.0);
    admob::resolve(env, game.activity.0);
    webview::resolve(env, game.activity.0);
    club::install(build);
    screen::install(build);
    restart::install(build);
    shop::install(build);
    scene::install(build);
    packs::install(build);
    downloader::install(build);
    verify::install(build);
    sales::install(build);
    inquiry::install(build);
    language::install(build);
    account::install(build);
    control::install(build);
    tickets::install(build);
    maps::install(build);
    vfs::install();
    frame::install(build, raw_vm);

    if GAME.set(game).is_err() {
        log::error("offline: installed twice");
        return false;
    }

    if !dispatch::before_frame(before_frame) || !dispatch::after_frame(after_frame) {
        log::error("offline: the patch's work cannot run each frame");
        return false;
    }

    calls::hook(env, target)
}

fn resolve(vm: Vm, env: Env) -> Option<(Game, Method)> {
    let activity = needed("the activity class", env.find_class(ACTIVITY))?;
    let target = needed("the activity's request method", env.method(activity, NEW_HTTP_REQUEST, NEW_HTTP_REQUEST_SIGNATURE))?;
    let byte_buffer = needed("the byte buffer class", env.find_class(c"java/nio/ByteBuffer"))?;
    let map = needed("the map class", env.find_class(c"java/util/HashMap"))?;

    let game = Game {
        vm,
        activity: needed("a reference to the activity class", env.global(activity))?,
        allocate_direct: Shared(needed("the byte buffer's allocator", env.static_method(byte_buffer, c"allocateDirect", c"(I)Ljava/nio/ByteBuffer;"))?),
        byte_buffer: needed("a reference to the byte buffer class", env.global(byte_buffer))?,
        map_get: Shared(needed("the map's getter", env.method(map, c"get", c"(Ljava/lang/Object;)Ljava/lang/Object;"))?),
        new_response: unsafe { mem::transmute::<*mut c_void, NewResponse>(game_symbol(c"Java_jp_co_ponos_battlecats_MyActivity_newResponse")?) },
        on_headers: unsafe { mem::transmute::<*mut c_void, OnHeaders>(game_symbol(c"Java_jp_co_ponos_battlecats_MyActivity_onResponseCodeHeaders")?) },
        on_data: unsafe { mem::transmute::<*mut c_void, OnData>(game_symbol(c"Java_jp_co_ponos_battlecats_MyActivity_onResponseData")?) },
        on_finish: unsafe { mem::transmute::<*mut c_void, OnFinish>(game_symbol(c"Java_jp_co_ponos_battlecats_MyActivity_onResponseFinish")?) },
    };

    Some((game, target))
}

fn needed<T>(what: &str, value: Option<T>) -> Option<T> {
    if value.is_none() {
        log::error(&format!("offline: {what} could not be found"));
    }

    value
}

fn game_symbol(name: &CStr) -> Option<*mut c_void> {
    needed(&name.to_string_lossy(), proxy::original(name).map(|symbol| symbol.as_ptr()))
}

pub(crate) fn request(env: Env, activity: Object, mut args: Args) -> i32 {
    let Some(game) = GAME.get() else {
        return 0;
    };

    let (method, url) = unsafe { (args.object(), args.object()) };
    let _timeout = unsafe { args.double() };
    let (headers, body, _cookies) = unsafe { (args.object(), args.object(), args.object()) };
    let (individual, direct) = unsafe { (args.int() != 0, args.int() != 0) };

    let request = Request {
        method: env.read_string(method).unwrap_or_default(),
        url: env.read_string(url).unwrap_or_default(),
        range: header(env, game, headers, "Range"),
        body: env.buffer(body).map(|(start, len)| unsafe { slice::from_raw_parts(start, len) }.to_vec()).unwrap_or_default(),
    };

    attach(env, activity);

    let answer = server::answer(&request);
    let verdict = match &answer {
        Answer::Fail => "refused".to_string(),
        Answer::Reply { code, body, .. } => format!("answered {code} with {} bytes", body.len()),
        Answer::Download { name, start } => format!("bundled {name} from byte {start}"),
        Answer::Claim { gift, body } => format!("gift {gift:016x} granted, answered 200 with {} bytes", body.len()),
    };
    log::info(&format!("offline: {} {} ({} bytes): {verdict}", request.method, request.url, request.body.len()));

    let handle = HANDLE.fetch_add(1, Ordering::Relaxed);
    let pending = Pending { handle, url: request.url, direct, individual, answer };

    let Ok(mut queue) = PENDING.lock() else {
        log::error("offline: the request queue is poisoned");
        return 0;
    };

    queue.push_back(pending);
    handle
}

pub(crate) fn prime(env: Env, object: Object) {
    if PRIMED.load(Ordering::Acquire) || object.is_null() {
        return;
    }

    let Some(game) = GAME.get() else {
        return;
    };

    let Some(class) = env.class_of(object) else {
        return;
    };

    let activity = env.same(class, game.activity.0);
    env.delete_local(class);

    if activity {
        PRIMED.store(true, Ordering::Release);
        attach(env, object);
    }
}

fn attach(env: Env, activity: Object) {
    apk::attach(env, activity);
    prefs::attach(env, activity);
    inquiry::attach(env, activity);
    vfs::index();
}

fn header(env: Env, game: &Game, headers: Object, name: &str) -> Option<String> {
    if headers.is_null() {
        return None;
    }

    let key = env.string(name);
    let value = env.call_object(headers, game.map_get.0, &[Value { object: key }]);
    let text = value.and_then(|value| env.read_string(value));

    env.delete_local(key);
    if let Some(value) = value {
        env.delete_local(value);
    }

    text
}

fn before_frame(env: Env, class: Object) {
    let Some(game) = GAME.get() else {
        return;
    };

    drain(game, env, class);
    ads::drain(env);
    webview::drain(env, class);
    screen::hasten();
}

fn after_frame(_: Env, _: Object) {
    if GAME.get().is_some() {
        control::settle();
        account::settle();
        save::flush();
    }
}

pub(crate) fn activity() -> Object {
    GAME.get().map_or(ptr::null_mut(), |game| game.activity.0)
}

fn drain(game: &'static Game, env: Env, class: Object) {
    let pending: Vec<Pending> = PENDING.lock().map(|mut queue| queue.drain(..).collect()).unwrap_or_default();

    for item in pending {
        if item.direct {
            let spawned = thread::Builder::new().name("offline-http".into()).spawn(move || on_worker(game, item));

            if let Err(err) = spawned {
                log::error(&format!("offline: a download thread could not start: {err}"));
            }
        } else {
            deliver(game, env, class, item);
        }
    }
}

fn on_worker(game: &Game, item: Pending) {
    let Some(env) = game.vm.attach() else {
        log::error(&format!("offline: a download thread could not attach to the VM for {}", item.url));
        return;
    };

    deliver(game, env, game.activity.0, item);
    game.vm.detach();
}

fn deliver(game: &Game, env: Env, class: Object, item: Pending) {
    if !env.push_frame(FRAME) {
        log::error(&format!("offline: no room for local references answering {}", item.url));
        return;
    }

    match &item.answer {
        Answer::Fail => fail(game, env, class, &item),
        Answer::Reply { code, kind, headers, body } => respond(game, env, class, &item, *code, (kind, headers), body),
        Answer::Download { name, start } => match Payload::open(name, *start) {
            Ok(payload) => {
                downloader::expect(payload.length);
                stream(game, env, class, &item, payload);
            }
            Err(Unavailable::Refused) => {
                log::info(&format!("offline: payload {name} is not among the bundled downloads, so the CDN refused it; answering 403"));
                downloader::expect(REFUSED.len() as u64);
                respond(game, env, class, &item, 403, ("application/xml", &[]), REFUSED);
            }
            Err(Unavailable::Broken) => fail(game, env, class, &item),
        },
        Answer::Claim { gift, body } => {
            gifts::record(*gift);
            respond(game, env, class, &item, 200, (server::JSON, &[]), body);
        }
    }

    env.pop_frame();
}

fn fail(game: &Game, env: Env, class: Object, item: &Pending) {
    if item.individual {
        unsafe { (game.on_finish)(env.raw(), class, item.handle, 1) };
    } else {
        let url = env.string(&item.url);
        let headers = env.string(EMPTY_HEADERS);
        unsafe { (game.new_response)(env.raw(), class, item.handle, 0, url, headers, ptr::null_mut(), 1) };
    }
}

fn respond(game: &Game, env: Env, class: Object, item: &Pending, code: i32, (kind, extra): (&str, &[(&str, String)]), body: &[u8]) {
    let url = env.string(&item.url);
    let more: String = extra.iter().map(|(name, value)| format!(r#","{name}":"{value}""#)).collect();
    let headers = env.string(&format!(r#"{{"Content-Length":"{}","Content-Type":"{kind}"{more}}}"#, body.len()));
    let buffer = direct_buffer(game, env, body);

    if item.individual {
        unsafe { (game.on_headers)(env.raw(), class, item.handle, code, url, headers) };
        if !body.is_empty() {
            unsafe { (game.on_data)(env.raw(), class, item.handle, buffer) };
        }
        unsafe { (game.on_finish)(env.raw(), class, item.handle, 0) };
    } else {
        unsafe { (game.new_response)(env.raw(), class, item.handle, code, url, headers, buffer, 0) };
    }
}

fn stream(game: &Game, env: Env, class: Object, item: &Pending, mut asset: Payload) {
    let remaining = asset.length - asset.start;
    let (code, headers) = match asset.start {
        0 => (200, format!(r#"{{"Content-Length":"{remaining}","Content-Type":"application/zip"}}"#)),
        start => (
            206,
            format!(r#"{{"Content-Length":"{remaining}","Content-Range":"bytes {start}-{}/{}","Content-Type":"application/zip"}}"#, asset.length.saturating_sub(1), asset.length),
        ),
    };
    let url = env.string(&item.url);
    let headers = env.string(&headers);
    let mut chunk = vec![0; CHUNK];

    let mut sent = 0u64;
    let began = Instant::now();

    if !item.individual {
        let mut body = Vec::new();
        while let read @ 1.. = asset.read(&mut chunk) {
            body.extend_from_slice(&chunk[..read]);
        }
        sent = body.len() as u64;
        let buffer = direct_buffer(game, env, &body);
        unsafe { (game.new_response)(env.raw(), class, item.handle, code, url, headers, buffer, 0) };
    } else {
        unsafe { (game.on_headers)(env.raw(), class, item.handle, code, url, headers) };

        while let read @ 1.. = asset.read(&mut chunk) {
            sent += read as u64;
            let buffer = direct_buffer(game, env, &chunk[..read]);
            unsafe { (game.on_data)(env.raw(), class, item.handle, buffer) };
            env.delete_local(buffer);
        }

        unsafe { (game.on_finish)(env.raw(), class, item.handle, 0) };
    }

    if sent < remaining {
        log::error(&format!("offline: {} stopped after {sent} of {remaining} bytes: the bundled store could not be read", item.url));
    } else {
        log::info(&format!("offline: streamed {} with {code}: {sent} bytes in {} ms", item.url, began.elapsed().as_millis()));
    }
}

fn direct_buffer(game: &Game, env: Env, bytes: &[u8]) -> Object {
    let Ok(len) = i32::try_from(bytes.len()) else {
        return ptr::null_mut();
    };

    let Some(buffer) = env.call_static_object(game.byte_buffer.0, game.allocate_direct.0, &[Value { int: len }]) else {
        log::error("offline: a response buffer could not be allocated");
        return ptr::null_mut();
    };

    if let Some((start, capacity)) = env.buffer(buffer) {
        unsafe { ptr::copy_nonoverlapping(bytes.as_ptr(), start, bytes.len().min(capacity)) };
    }

    buffer
}
