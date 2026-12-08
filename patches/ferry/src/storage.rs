use std::{
    borrow::Cow,
    ffi::CStr,
    fs::{self, File},
    io::{self, ErrorKind, Read, Write},
    path::{Path, PathBuf},
    ptr,
};

use proxy::{
    jni::{Env, Object, Shared, Value},
    log, save,
};

use super::{
    check::{self, Rules, Verdict},
    transfer::{failed, needed, reason},
};

const SAVE: &str = "SAVE_DATA";
const KEPT: &str = "SAVE_DATA.bak";
const FRESH: &str = "SAVE_DATA.import";
const SWAP: &str = "SAVE_DATA.swap";
const STALE: &[&str] = &["SAVE_DATA.BACKUP", "SAVE_DATA.OLD", "event_0.dat", "event_1.dat", "event_2.dat"];
const LEGACY: &str = "save";
const LARGEST: usize = 64 << 20;
const CHUNK: usize = 64 << 10;
const VOLUME: &str = "external_primary";
const DOWNLOAD: &str = "Download/";
const BINARY: &str = "application/octet-stream";

const EXPORTED: &str = "Exported";
const EXPORTED_TO_DOWNLOAD: &str = "Exported to Download";
const FOLDER: &str = "the game's folder in Android/data";
const NOTHING: &str = "There's no save to export yet";
const UNREADABLE: &str = "The save couldn't be read";
const UNWRITABLE: &str = "The file couldn't be written";
pub(crate) const FILE_UNREADABLE: &str = "The file couldn't be read";
pub(crate) const NOT_A_SAVE: &str = "This file isn't a save, or it's damaged";
const NOT_REPLACED: &str = "The save couldn't be replaced, so nothing changed";
const NO_BACKUP: &str = "There's no backup to restore";
const BACKUP_UNREADABLE: &str = "The backup couldn't be read";
const NOT_RESTORED: &str = "The backup couldn't be restored, so nothing changed";

struct Function {
    class: Shared,
    method: Shared,
}

enum Column {
    Text(&'static str),
    Number(i32),
}

pub(crate) struct Storage {
    files: Shared,
    external: Shared,
    path: Shared,
    resolver: Shared,
    input: Shared,
    output: Shared,
    media: Option<Function>,
    open_asset: Shared,
    asset_input: Shared,
    asset_close: Shared,
    read: Shared,
    close_input: Shared,
    write: Shared,
    close_output: Shared,
    assets: Shared,
    asset: Shared,
    uri_text: Shared,
    insert: Shared,
    update: Shared,
    delete: Shared,
    values: Shared,
    values_new: Shared,
    put_text: Shared,
    put_number: Shared,
    integer: Shared,
    boxed: Shared,
    downloads: Option<Function>,
    package: Shared,
    manager: Shared,
    launch: Shared,
    component: Shared,
    intent: Shared,
    restart: Shared,
    start: Shared,
    preferences: Shared,
    edit: Shared,
    forget: Shared,
    commit: Shared,
}

pub(crate) fn resolve(env: Env) -> Option<Storage> {
    let class = |name: &CStr| needed(env, &format!("class {}", name.to_string_lossy()), env.find_class(name));
    let context = class(c"android/content/Context")?;
    let activity = class(c"android/app/Activity")?;
    let file = class(c"java/io/File")?;
    let resolver = class(c"android/content/ContentResolver")?;
    let input = class(c"java/io/InputStream")?;
    let output = class(c"java/io/OutputStream")?;
    let assets = class(c"android/content/res/AssetManager")?;
    let uri = class(c"android/net/Uri")?;
    let media_store = class(c"android/provider/MediaStore")?;
    let asset_file = class(c"android/content/res/AssetFileDescriptor")?;
    let values = class(c"android/content/ContentValues")?;
    let integer = class(c"java/lang/Integer")?;
    let manager = class(c"android/content/pm/PackageManager")?;
    let intent = class(c"android/content/Intent")?;
    let preferences = class(c"android/content/SharedPreferences")?;
    let editor = class(c"android/content/SharedPreferences$Editor")?;
    let method = |class, name: &CStr, signature: &CStr| needed(env, &format!("method {} {}", name.to_string_lossy(), signature.to_string_lossy()), env.method(class, name, signature)).map(Shared);
    let function = |class, name: &CStr, signature: &CStr| needed(env, &format!("static method {} {}", name.to_string_lossy(), signature.to_string_lossy()), env.static_method(class, name, signature)).map(Shared);
    let global = |class| needed(env, "a global reference", env.global(class));
    let optional = |class: Option<Object>, name: &CStr, signature: &CStr| {
        let class = class?;
        Some(Function { method: Shared(env.static_method(class, name, signature)?), class: env.global(class)? })
    };

    let media = optional(Some(media_store), c"getMediaUri", c"(Landroid/content/Context;Landroid/net/Uri;)Landroid/net/Uri;");
    let downloads = optional(env.find_class(c"android/provider/MediaStore$Downloads"), c"getContentUri", c"(Ljava/lang/String;)Landroid/net/Uri;");
    if media.is_none() || downloads.is_none() {
        log::info(&format!("ferry: this Android has no Download collection ({}); an export without the file picker goes to {FOLDER}", reason(env)));
    }

    Some(Storage {
        files: method(context, c"getFilesDir", c"()Ljava/io/File;")?,
        external: method(context, c"getExternalFilesDir", c"(Ljava/lang/String;)Ljava/io/File;")?,
        path: method(file, c"getAbsolutePath", c"()Ljava/lang/String;")?,
        resolver: method(context, c"getContentResolver", c"()Landroid/content/ContentResolver;")?,
        input: method(resolver, c"openInputStream", c"(Landroid/net/Uri;)Ljava/io/InputStream;")?,
        output: method(resolver, c"openOutputStream", c"(Landroid/net/Uri;Ljava/lang/String;)Ljava/io/OutputStream;")?,
        media,
        open_asset: method(resolver, c"openAssetFileDescriptor", c"(Landroid/net/Uri;Ljava/lang/String;)Landroid/content/res/AssetFileDescriptor;")?,
        asset_input: method(asset_file, c"createInputStream", c"()Ljava/io/FileInputStream;")?,
        asset_close: method(asset_file, c"close", c"()V")?,
        read: method(input, c"read", c"([B)I")?,
        close_input: method(input, c"close", c"()V")?,
        write: method(output, c"write", c"([BII)V")?,
        close_output: method(output, c"close", c"()V")?,
        assets: method(context, c"getAssets", c"()Landroid/content/res/AssetManager;")?,
        asset: method(assets, c"open", c"(Ljava/lang/String;)Ljava/io/InputStream;")?,
        uri_text: method(uri, c"toString", c"()Ljava/lang/String;")?,
        insert: method(resolver, c"insert", c"(Landroid/net/Uri;Landroid/content/ContentValues;)Landroid/net/Uri;")?,
        update: method(resolver, c"update", c"(Landroid/net/Uri;Landroid/content/ContentValues;Ljava/lang/String;[Ljava/lang/String;)I")?,
        delete: method(resolver, c"delete", c"(Landroid/net/Uri;Ljava/lang/String;[Ljava/lang/String;)I")?,
        values_new: method(values, c"<init>", c"()V")?,
        put_text: method(values, c"put", c"(Ljava/lang/String;Ljava/lang/String;)V")?,
        put_number: method(values, c"put", c"(Ljava/lang/String;Ljava/lang/Integer;)V")?,
        values: global(values)?,
        boxed: function(integer, c"valueOf", c"(I)Ljava/lang/Integer;")?,
        integer: global(integer)?,
        downloads,
        package: method(context, c"getPackageName", c"()Ljava/lang/String;")?,
        manager: method(context, c"getPackageManager", c"()Landroid/content/pm/PackageManager;")?,
        launch: method(manager, c"getLaunchIntentForPackage", c"(Ljava/lang/String;)Landroid/content/Intent;")?,
        component: method(intent, c"getComponent", c"()Landroid/content/ComponentName;")?,
        restart: function(intent, c"makeRestartActivityTask", c"(Landroid/content/ComponentName;)Landroid/content/Intent;")?,
        intent: global(intent)?,
        start: method(activity, c"startActivity", c"(Landroid/content/Intent;)V")?,
        preferences: method(context, c"getSharedPreferences", c"(Ljava/lang/String;I)Landroid/content/SharedPreferences;")?,
        edit: method(preferences, c"edit", c"()Landroid/content/SharedPreferences$Editor;")?,
        forget: method(editor, c"remove", c"(Ljava/lang/String;)Landroid/content/SharedPreferences$Editor;")?,
        commit: method(editor, c"commit", c"()Z")?,
    })
}

impl Storage {
    pub(crate) fn export(&self, env: Env, activity: Object, document: Object, rules: &Rules) -> Cow<'static, str> {
        let bytes = match self.current(env, activity, rules) {
            Ok(bytes) => bytes,
            Err(text) => return Cow::Borrowed(text),
        };

        let written = self.resolver(env, activity).is_some_and(|resolver| self.write_document(env, resolver, document, &bytes));
        Cow::Borrowed(if written { EXPORTED } else { UNWRITABLE })
    }

    pub(crate) fn export_unpicked(&self, env: Env, activity: Object, rules: &Rules) -> Cow<'static, str> {
        let bytes = match self.current(env, activity, rules) {
            Ok(bytes) => bytes,
            Err(text) => return Cow::Borrowed(text),
        };

        self.downloads.as_ref().map_or_else(|| self.export_to_folder(env, activity, &bytes), |downloads| Cow::Borrowed(self.export_to_download(env, activity, downloads, &bytes)))
    }

    fn export_to_folder(&self, env: Env, activity: Object, bytes: &[u8]) -> Cow<'static, str> {
        let Some(folder) = self.folder(env, activity, true) else {
            return Cow::Borrowed(UNWRITABLE);
        };

        let written = unused(&folder).and_then(|(path, mut file)| {
            file.write_all(bytes).and_then(|()| file.sync_all()).map(|()| shown(&path)).inspect_err(|_| {
                let _ = fs::remove_file(&path);
            })
        });

        written.map_or_else(
            |err| {
                log::warn(&format!("ferry: the save could not be exported to {}: {err}", folder.display()));
                Cow::Borrowed(UNWRITABLE)
            },
            |path| Cow::Owned(format!("{EXPORTED} to {path}")),
        )
    }

    fn export_to_download(&self, env: Env, activity: Object, downloads: &Function, bytes: &[u8]) -> &'static str {
        let Some(resolver) = self.resolver(env, activity) else {
            return UNWRITABLE;
        };

        let Some(collection) = text(env, VOLUME).and_then(|volume| env.call_static_object(downloads.class.0, downloads.method.0, &[Value { object: volume }])) else {
            failed(env, "the Download collection could not be found");
            return UNWRITABLE;
        };

        let columns = [("_display_name", Column::Text(SAVE)), ("mime_type", Column::Text(BINARY)), ("relative_path", Column::Text(DOWNLOAD)), ("is_pending", Column::Number(1))];
        let Some(values) = self.columns(env, &columns) else {
            return UNWRITABLE;
        };

        let Some(document) = env.call_object(resolver, self.insert.0, &[Value { object: collection }, Value { object: values }]) else {
            failed(env, "no file could be made in Download");
            return UNWRITABLE;
        };

        let none = Value { object: ptr::null_mut() };
        if !self.write_document(env, resolver, document, bytes) {
            if env.call_int(resolver, self.delete.0, &[Value { object: document }, none, none]).is_none() {
                failed(env, "the unfinished file in Download could not be removed");
            }
            return UNWRITABLE;
        }

        let published = self.columns(env, &[("is_pending", Column::Number(0))]).and_then(|values| env.call_int(resolver, self.update.0, &[Value { object: document }, Value { object: values }, none, none]));
        if published != Some(1) {
            failed(env, "the export in Download could not be marked finished; it may stay hidden");
        }

        EXPORTED_TO_DOWNLOAD
    }

    pub(crate) fn read_document(&self, env: Env, activity: Object, document: Object) -> Result<Vec<u8>, &'static str> {
        let resolver = self.resolver(env, activity).ok_or(FILE_UNREADABLE)?;
        let name = self.named(env, document);

        let direct = self.read_stream(env, resolver, document, &name);
        if matches!(direct, Ok(_) | Err(NOT_A_SAVE)) {
            return direct;
        }

        if let Some(media) = &self.media {
            match env.call_static_object(media.class.0, media.method.0, &[Value { object: activity }, Value { object: document }]) {
                Some(uri) => {
                    let media_name = self.named(env, uri);
                    log::info(&format!("ferry: reading {name} through MediaStore as {media_name}"));
                    let through = self.read_stream(env, resolver, uri, &media_name);
                    if matches!(through, Ok(_) | Err(NOT_A_SAVE)) {
                        return through;
                    }
                }
                None => failed(env, &format!("{name} has no MediaStore equivalent")),
            }
        }

        log::info(&format!("ferry: reading {name} through a read-write open"));
        self.read_writable(env, resolver, document, &name)
    }

    fn read_stream(&self, env: Env, resolver: Object, document: Object, name: &str) -> Result<Vec<u8>, &'static str> {
        let Some(stream) = env.call_object(resolver, self.input.0, &[Value { object: document }]) else {
            failed(env, &format!("{name} could not be opened"));
            return Err(FILE_UNREADABLE);
        };

        self.drain(env, stream)
    }

    fn read_writable(&self, env: Env, resolver: Object, document: Object, name: &str) -> Result<Vec<u8>, &'static str> {
        let Some(asset) = text(env, "rw").and_then(|mode| env.call_object(resolver, self.open_asset.0, &[Value { object: document }, Value { object: mode }])) else {
            failed(env, &format!("{name} could not be opened read-write"));
            return Err(FILE_UNREADABLE);
        };

        let Some(stream) = env.call_object(asset, self.asset_input.0, &[]) else {
            failed(env, &format!("{name} gave no stream from its read-write open"));
            if !env.call_void(asset, self.asset_close.0, &[]) {
                failed(env, "a file did not close cleanly");
            }
            return Err(FILE_UNREADABLE);
        };

        self.drain(env, stream)
    }

    pub(crate) fn read_folder(&self, env: Env, activity: Object) -> Result<Vec<u8>, Cow<'static, str>> {
        let Some(folder) = self.folder(env, activity, true) else {
            return Err(Cow::Borrowed(FILE_UNREADABLE));
        };

        let path = folder.join(SAVE);
        let mut bytes = Vec::new();
        match File::open(&path).and_then(|file| file.take(LARGEST as u64 + 1).read_to_end(&mut bytes)) {
            Ok(_) if bytes.len() > LARGEST => Err(Cow::Borrowed(NOT_A_SAVE)),
            Ok(_) => Ok(bytes),
            Err(err) if err.kind() == ErrorKind::NotFound => Err(Cow::Owned(format!("There's no save at {}", shown(&path)))),
            Err(err) => {
                log::warn(&format!("ferry: {} could not be read: {err}", path.display()));
                Err(Cow::Borrowed(FILE_UNREADABLE))
            }
        }
    }

    pub(crate) fn picture(&self, env: Env, activity: Object, name: &str) -> Option<Vec<u8>> {
        let file = text(env, name);
        let Some(stream) = env.call_object(activity, self.assets.0, &[]).zip(file).and_then(|(manager, file)| env.call_object(manager, self.asset.0, &[Value { object: file }])) else {
            let why = reason(env);
            log::info(&format!("ferry: the picture {name} could not be read from the game's assets ({why}); the page goes without it"));
            return None;
        };

        self.drain(env, stream).ok()
    }

    pub(crate) fn location(&self, env: Env, activity: Object) -> String {
        self.folder(env, activity, true).map_or_else(|| String::from(FOLDER), |folder| shown(&folder.join(SAVE)))
    }

    pub(crate) fn destination(&self, env: Env, activity: Object) -> String {
        if self.downloads.is_some() {
            return String::from("Download");
        }

        self.folder(env, activity, true).map_or_else(|| String::from(FOLDER), |folder| shown(&folder))
    }

    pub(crate) fn apply(&self, env: Env, activity: Object, bytes: &[u8], rules: &Rules) -> Cow<'static, str> {
        if check::verify(bytes, rules) != Verdict::Valid {
            log::error("ferry: a save that does not verify reached the import; nothing was imported");
            return Cow::Borrowed(NOT_A_SAVE);
        }

        self.put(env, activity, bytes, NOT_REPLACED, "an imported save")
    }

    pub(crate) fn has_backup(&self, env: Env, activity: Object) -> bool {
        self.folder(env, activity, false).is_some_and(|folder| folder.join(KEPT).is_file())
    }

    pub(crate) fn backup(&self, env: Env, activity: Object) -> Result<Vec<u8>, &'static str> {
        let path = self.folder(env, activity, false).ok_or(BACKUP_UNREADABLE)?.join(KEPT);
        fs::read(&path).map_err(|err| {
            if err.kind() == ErrorKind::NotFound {
                NO_BACKUP
            } else {
                log::warn(&format!("ferry: {} could not be read: {err}", path.display()));
                BACKUP_UNREADABLE
            }
        })
    }

    pub(crate) fn restore(&self, env: Env, activity: Object, bytes: &[u8], rules: &Rules) -> Cow<'static, str> {
        if check::verify(bytes, rules) != Verdict::Valid {
            log::error("ferry: a backup that does not verify reached the restore; nothing was restored");
            return Cow::Borrowed(NOT_A_SAVE);
        }

        self.put(env, activity, bytes, NOT_RESTORED, "the backup")
    }

    fn put(&self, env: Env, activity: Object, bytes: &[u8], refusal: &'static str, what: &str) -> Cow<'static, str> {
        if !save::now() {
            log::info(&format!("ferry: the game could not be saved first; {KEPT} gets the save as the game last wrote it"));
        }

        let Some(folder) = self.folder(env, activity, false) else {
            return Cow::Borrowed(refusal);
        };

        if let Err(err) = swap_in(&folder, bytes) {
            log::error(&format!("ferry: {what} could not be put in place: {err}"));
            return Cow::Borrowed(refusal);
        }

        self.forget_legacy(env, activity);
        log::info(&format!("ferry: {what} is in place; the previous save is kept as {KEPT}, and the game restarts"));
        self.relaunch(env, activity);
        unsafe { libc::_exit(0) }
    }

    fn current(&self, env: Env, activity: Object, rules: &Rules) -> Result<Vec<u8>, &'static str> {
        if !save::now() {
            log::info("ferry: the game could not be saved first; the export is the save as the game last wrote it");
        }

        let path = self.folder(env, activity, false).ok_or(UNREADABLE)?.join(SAVE);
        let bytes = fs::read(&path).map_err(|err| {
            if err.kind() == ErrorKind::NotFound {
                NOTHING
            } else {
                log::warn(&format!("ferry: {} could not be read: {err}", path.display()));
                UNREADABLE
            }
        })?;

        if check::verify(&bytes, rules) != Verdict::Valid {
            log::warn("ferry: the game's own save does not verify, so it is not exported");
            return Err(UNREADABLE);
        }

        Ok(bytes)
    }

    fn resolver(&self, env: Env, activity: Object) -> Option<Object> {
        let resolver = env.call_object(activity, self.resolver.0, &[]);
        if resolver.is_none() {
            failed(env, "the content resolver could not be reached");
        }
        resolver
    }

    fn folder(&self, env: Env, activity: Object, external: bool) -> Option<PathBuf> {
        let folder = if external { env.call_object(activity, self.external.0, &[Value { object: ptr::null_mut() }]) } else { env.call_object(activity, self.files.0, &[]) };
        let path = folder.and_then(|folder| env.call_object(folder, self.path.0, &[])).and_then(|path| env.read_string(path)).map(PathBuf::from);
        if path.is_none() {
            failed(env, if external { "the game's folder in Android/data could not be found" } else { "the game's files folder could not be found" });
        }
        path
    }

    fn named(&self, env: Env, document: Object) -> String {
        env.call_object(document, self.uri_text.0, &[]).and_then(|text| env.read_string(text)).unwrap_or_else(|| String::from("the chosen file"))
    }

    fn drain(&self, env: Env, stream: Object) -> Result<Vec<u8>, &'static str> {
        let read = self.pull(env, stream);
        if !env.call_void(stream, self.close_input.0, &[]) {
            failed(env, "a file did not close cleanly after reading");
        }
        read
    }

    fn pull(&self, env: Env, stream: Object) -> Result<Vec<u8>, &'static str> {
        let Some(buffer) = env.new_byte_array(CHUNK as i32) else {
            failed(env, "no buffer could be made for reading a file");
            return Err(FILE_UNREADABLE);
        };

        let mut bytes = Vec::new();
        let mut chunk = vec![0; CHUNK];
        loop {
            let Some(count) = env.call_int(stream, self.read.0, &[Value { object: buffer }]) else {
                failed(env, "a file could not be read");
                return Err(FILE_UNREADABLE);
            };
            let Some(count) = usize::try_from(count).ok().filter(|&count| count > 0).map(|count| count.min(CHUNK)) else {
                return Ok(bytes);
            };
            if !env.read_bytes(buffer, &mut chunk[..count]) {
                failed(env, "a file's bytes could not be copied");
                return Err(FILE_UNREADABLE);
            }
            bytes.extend_from_slice(&chunk[..count]);
            if bytes.len() > LARGEST {
                log::warn("ferry: the chosen file is too large to be a save");
                return Err(NOT_A_SAVE);
            }
        }
    }

    fn write_document(&self, env: Env, resolver: Object, document: Object, bytes: &[u8]) -> bool {
        let name = self.named(env, document);
        let Some(stream) = self.open_output(env, resolver, document, "wt").or_else(|| {
            let why = reason(env);
            log::info(&format!("ferry: {name} refused a truncating write ({why}); trying a plain write"));
            self.open_output(env, resolver, document, "w")
        }) else {
            failed(env, &format!("{name} could not be opened for writing"));
            return false;
        };

        let poured = self.pour(env, stream, bytes);
        let closed = env.call_void(stream, self.close_output.0, &[]);
        if !closed {
            failed(env, "the chosen file did not close cleanly; it may be incomplete");
        }
        poured && closed
    }

    fn open_output(&self, env: Env, resolver: Object, document: Object, mode: &str) -> Option<Object> {
        text(env, mode).and_then(|mode| env.call_object(resolver, self.output.0, &[Value { object: document }, Value { object: mode }]))
    }

    fn pour(&self, env: Env, stream: Object, bytes: &[u8]) -> bool {
        let Some(buffer) = env.new_byte_array(CHUNK as i32) else {
            failed(env, "no buffer could be made for writing a file");
            return false;
        };

        for piece in bytes.chunks(CHUNK) {
            if !env.write_bytes(buffer, piece) {
                failed(env, "a file's bytes could not be copied");
                return false;
            }
            if !env.call_void(stream, self.write.0, &[Value { object: buffer }, Value { int: 0 }, Value { int: piece.len() as i32 }]) {
                failed(env, "the chosen file could not be written");
                return false;
            }
        }
        true
    }

    fn columns(&self, env: Env, columns: &[(&str, Column)]) -> Option<Object> {
        let Some(values) = env.new_object(self.values.0, self.values_new.0, &[]) else {
            failed(env, "no content values could be made");
            return None;
        };

        for (name, column) in columns {
            let put = text(env, name).is_some_and(|name| match *column {
                Column::Text(value) => text(env, value).is_some_and(|value| env.call_void(values, self.put_text.0, &[Value { object: name }, Value { object: value }])),
                Column::Number(value) => env
                    .call_static_object(self.integer.0, self.boxed.0, &[Value { int: value }])
                    .is_some_and(|value| env.call_void(values, self.put_number.0, &[Value { object: name }, Value { object: value }])),
            });
            if !put {
                failed(env, &format!("the column {name} could not be set"));
                return None;
            }
        }

        Some(values)
    }

    fn forget_legacy(&self, env: Env, activity: Object) {
        let forgotten = text(env, LEGACY)
            .zip(text(env, SAVE))
            .and_then(|(name, key)| {
                let preferences = env.call_object(activity, self.preferences.0, &[Value { object: name }, Value { int: 0 }])?;
                let editor = env.call_object(preferences, self.edit.0, &[])?;
                env.call_object(editor, self.forget.0, &[Value { object: key }])?;
                env.call_boolean(editor, self.commit.0, &[])
            })
            .is_some_and(|done| done != 0);

        if !forgotten {
            failed(env, "the game's old save preference could not be cleared");
        }
    }

    fn relaunch(&self, env: Env, activity: Object) {
        let started = self.restart_intent(env, activity).is_some_and(|intent| env.call_void(activity, self.start.0, &[Value { object: intent }]));
        if !started {
            failed(env, "the game could not reopen itself; it closes and opens again from its icon");
        }
    }

    fn restart_intent(&self, env: Env, activity: Object) -> Option<Object> {
        let package = env.call_object(activity, self.package.0, &[])?;
        let manager = env.call_object(activity, self.manager.0, &[])?;
        let launch = env.call_object(manager, self.launch.0, &[Value { object: package }])?;
        let component = env.call_object(launch, self.component.0, &[])?;
        env.call_static_object(self.intent.0, self.restart.0, &[Value { object: component }])
    }
}

fn text(env: Env, value: &str) -> Option<Object> {
    Some(env.string(value)).filter(|text| !text.is_null())
}

fn swap_in(folder: &Path, bytes: &[u8]) -> io::Result<()> {
    let save = folder.join(SAVE);
    let swap = folder.join(SWAP);
    let current = match fs::read(&save) {
        Ok(current) => Some(current),
        Err(err) if err.kind() == ErrorKind::NotFound => None,
        Err(err) => return Err(err),
    };

    if let Some(current) = &current {
        durable(&swap, current)?;
    }

    let fresh = folder.join(FRESH);
    if let Err(err) = durable(&fresh, bytes).and_then(|()| fs::rename(&fresh, &save)) {
        let _ = fs::remove_file(&fresh);
        let _ = fs::remove_file(&swap);
        return Err(err);
    }

    if current.is_some()
        && let Err(err) = fs::rename(&swap, folder.join(KEPT))
    {
        log::error(&format!("ferry: the previous save could not be named {KEPT}; it stays as {SWAP}: {err}"));
    }

    for name in STALE {
        if let Err(err) = fs::remove_file(folder.join(name))
            && err.kind() != ErrorKind::NotFound
        {
            log::warn(&format!("ferry: {name} could not be removed after the save was put in place: {err}"));
        }
    }

    if let Err(err) = File::open(folder).and_then(|folder| folder.sync_all()) {
        log::warn(&format!("ferry: the files folder could not be synced after the save was put in place: {err}"));
    }

    Ok(())
}

fn unused(folder: &Path) -> io::Result<(PathBuf, File)> {
    let mut copy = 0;
    loop {
        let path = folder.join(if copy == 0 { String::from(SAVE) } else { format!("{SAVE} ({copy})") });
        match File::create_new(&path) {
            Ok(file) => return Ok((path, file)),
            Err(err) if err.kind() == ErrorKind::AlreadyExists => copy += 1,
            Err(err) => return Err(err),
        }
    }
}

fn durable(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

fn shown(path: &Path) -> String {
    let text = path.to_string_lossy();
    text.find("Android/").map_or_else(|| text.to_string(), |at| text[at..].to_owned())
}
