use std::ffi::CStr;

use proxy::{
    jni::{Env, Object, Shared, Value},
    log,
};

use super::transfer::{Kind, failed, needed};

const KEY: &str = "ferry.pick";
const RESULT_OK: i32 = -1;
const CREATE: &str = "android.intent.action.CREATE_DOCUMENT";
const OPEN: &str = "android.intent.action.OPEN_DOCUMENT";
const OPENABLE: &str = "android.intent.category.OPENABLE";
const TITLE: &str = "android.intent.extra.TITLE";
const BINARY: &str = "application/octet-stream";
const ANY: &str = "*/*";
const NAME: &str = "SAVE_DATA";

pub(crate) struct Member {
    pub(crate) name: &'static CStr,
    pub(crate) signature: &'static CStr,
}

pub(crate) struct Dex {
    pub(crate) owner: &'static CStr,
    pub(crate) registry: &'static CStr,
    pub(crate) getter: Member,
    pub(crate) register: Member,
    pub(crate) codes: Member,
    pub(crate) pending: Member,
    pub(crate) result: &'static CStr,
    pub(crate) code: Member,
    pub(crate) data: Member,
}

pub(crate) struct Picker {
    getter: Shared,
    register: Shared,
    codes: Shared,
    pending: Shared,
    result: Shared,
    code: Shared,
    data: Shared,
    integer: Shared,
    map_get: Shared,
    int_value: Shared,
    parcelable: Shared,
    remove: Shared,
    intent: Shared,
    intent_new: Shared,
    category: Shared,
    kind: Shared,
    extra: Shared,
    uri: Shared,
    start: Shared,
}

pub(crate) enum Picked {
    Cancelled,
    Unreadable,
    Document(Object),
}

pub(crate) fn resolve(env: Env, dex: &Dex) -> Option<Picker> {
    let class = |name: &CStr| needed(env, &format!("class {}", name.to_string_lossy()), env.find_class(name));
    let owner = class(dex.owner)?;
    let registry = class(dex.registry)?;
    let result = class(dex.result)?;
    let map = class(c"java/util/HashMap")?;
    let integer = class(c"java/lang/Integer")?;
    let bundle = class(c"android/os/Bundle")?;
    let intent = class(c"android/content/Intent")?;
    let activity = class(c"android/app/Activity")?;
    let call = |class, name: &CStr, signature: &CStr| needed(env, &format!("method {} {}", name.to_string_lossy(), signature.to_string_lossy()), env.method(class, name, signature)).map(Shared);
    let method = |class, member: &Member| call(class, member.name, member.signature);
    let field = |class, member: &Member| needed(env, &format!("field {} {}", member.name.to_string_lossy(), member.signature.to_string_lossy()), env.field(class, member.name, member.signature)).map(Shared);
    let global = |class| needed(env, "a global reference", env.global(class));

    Some(Picker {
        getter: method(owner, &dex.getter)?,
        register: method(registry, &dex.register)?,
        codes: field(registry, &dex.codes)?,
        pending: field(registry, &dex.pending)?,
        code: field(result, &dex.code)?,
        data: field(result, &dex.data)?,
        result: global(result)?,
        int_value: call(integer, c"intValue", c"()I")?,
        integer: global(integer)?,
        map_get: call(map, c"get", c"(Ljava/lang/Object;)Ljava/lang/Object;")?,
        parcelable: call(bundle, c"getParcelable", c"(Ljava/lang/String;)Landroid/os/Parcelable;")?,
        remove: call(bundle, c"remove", c"(Ljava/lang/String;)V")?,
        intent_new: call(intent, c"<init>", c"(Ljava/lang/String;)V")?,
        category: call(intent, c"addCategory", c"(Ljava/lang/String;)Landroid/content/Intent;")?,
        kind: call(intent, c"setType", c"(Ljava/lang/String;)Landroid/content/Intent;")?,
        extra: call(intent, c"putExtra", c"(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;")?,
        uri: call(intent, c"getData", c"()Landroid/net/Uri;")?,
        intent: global(intent)?,
        start: call(activity, c"startActivityForResult", c"(Landroid/content/Intent;I)V")?,
    })
}

impl Picker {
    pub(crate) fn start(&self, env: Env, activity: Object, kind: Kind) -> bool {
        let Some(code) = self.reserve(env, activity) else {
            return false;
        };

        let Some(intent) = self.request(env, kind) else {
            failed(env, "the file picker's request could not be built");
            return false;
        };

        let started = env.call_void(activity, self.start.0, &[Value { object: intent }, Value { int: code }]);
        if !started {
            failed(env, "the file picker could not be opened");
        }
        started
    }

    pub(crate) fn take(&self, env: Env, activity: Object) -> Option<Picked> {
        let key = env.string(KEY);
        if key.is_null() {
            return None;
        }

        let Some(pending) = env.call_object(activity, self.getter.0, &[]).and_then(|registry| env.object_field(registry, self.pending.0)) else {
            failed(env, "the file picker's answers could not be reached");
            return Some(Picked::Unreadable);
        };

        let Some(result) = env.call_object(pending, self.parcelable.0, &[Value { object: key }]) else {
            return env.failure().map(|why| {
                log::warn(&format!("ferry: the file picker's answer could not be read ({why})"));
                Picked::Unreadable
            });
        };

        if !env.call_void(pending, self.remove.0, &[Value { object: key }]) {
            failed(env, "the file picker's answer could not be cleared");
        }

        if !env.is_instance(result, self.result.0) {
            log::warn("ferry: the file picker's answer is not a result; it is dropped");
            return Some(Picked::Unreadable);
        }

        let code = env.int_field(result, self.code.0);
        let document = (code == RESULT_OK).then(|| env.object_field(result, self.data.0)).flatten().and_then(|data| env.call_object(data, self.uri.0, &[]));
        if code == RESULT_OK && document.is_none() {
            failed(env, "the file picker answered without a file");
        }
        Some(document.map_or(Picked::Cancelled, Picked::Document))
    }

    fn reserve(&self, env: Env, activity: Object) -> Option<i32> {
        let key = env.string(KEY);
        if key.is_null() {
            failed(env, "the file picker's key could not be made");
            return None;
        }

        let Some(registry) = env.call_object(activity, self.getter.0, &[]) else {
            failed(env, "the activity's result registry could not be reached");
            return None;
        };

        if !env.call_void(registry, self.register.0, &[Value { object: key }]) {
            failed(env, "the file picker's key could not be registered");
            return None;
        }

        let Some(pending) = env.object_field(registry, self.pending.0) else {
            failed(env, "the registry's answers could not be reached");
            return None;
        };
        if !env.call_void(pending, self.remove.0, &[Value { object: key }]) {
            failed(env, "an old file picker answer could not be cleared");
        }

        let code = env.object_field(registry, self.codes.0).and_then(|codes| env.call_object(codes, self.map_get.0, &[Value { object: key }])).filter(|code| env.is_instance(*code, self.integer.0));
        let code = code.and_then(|code| env.call_int(code, self.int_value.0, &[]));
        if code.is_none() {
            failed(env, "no request code was given to the file picker");
        }
        code
    }

    fn request(&self, env: Env, kind: Kind) -> Option<Object> {
        let (action, kind_of) = match kind {
            Kind::Export => (CREATE, BINARY),
            Kind::Import => (OPEN, ANY),
        };

        let text = |value: &str| Some(env.string(value)).filter(|text| !text.is_null());
        let intent = env.new_object(self.intent.0, self.intent_new.0, &[Value { object: text(action)? }])?;
        env.call_object(intent, self.category.0, &[Value { object: text(OPENABLE)? }])?;
        env.call_object(intent, self.kind.0, &[Value { object: text(kind_of)? }])?;

        if kind == Kind::Export {
            env.call_object(intent, self.extra.0, &[Value { object: text(TITLE)? }, Value { object: text(NAME)? }])?;
        }

        Some(intent)
    }
}
