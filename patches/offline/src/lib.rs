#[cfg(target_os = "android")]
mod ads;
#[cfg(target_os = "android")]
mod boost;
#[cfg(target_os = "android")]
mod bundle;
#[cfg(target_os = "android")]
mod calendar;
#[cfg(target_os = "android")]
mod catalog;
#[cfg(target_os = "android")]
mod club;
#[cfg(target_os = "android")]
mod cxx;
#[cfg(target_os = "android")]
mod downloader;
#[cfg(target_os = "android")]
mod frame;
#[cfg(target_os = "android")]
mod gacha;
#[cfg(target_os = "android")]
mod image;
#[cfg(target_os = "android")]
mod imports;
#[cfg(target_os = "android")]
mod inquiry;
#[cfg(target_os = "android")]
mod integrity;
#[cfg(target_os = "android")]
mod jni;
#[cfg(target_os = "android")]
mod overrides;
#[cfg(target_os = "android")]
mod packs;
#[cfg(target_os = "android")]
mod page;
#[cfg(any(target_os = "android", test))]
mod payload;
#[cfg(target_os = "android")]
mod prefs;
#[cfg(target_os = "android")]
mod random;
#[cfg(target_os = "android")]
mod schedule;
#[cfg(target_os = "android")]
mod sales;
#[cfg(target_os = "android")]
mod screen;
#[cfg(target_os = "android")]
mod seed;
#[cfg(target_os = "android")]
mod special;
#[cfg(target_os = "android")]
mod stage;
#[cfg(target_os = "android")]
mod server;
#[cfg(target_os = "android")]
mod table;
#[cfg(target_os = "android")]
mod transport;
#[cfg(target_os = "android")]
mod varargs;
#[cfg(target_os = "android")]
mod verify;
#[cfg(target_os = "android")]
mod vfs;
#[cfg(target_os = "android")]
mod webview;

use proxy::{Build, Edit, Patch, Permission, Region, Text};

#[cfg(target_arch = "aarch64")]
const BUILDS: &[Build] = &[Build { id: "d0fb41f0a8376c57634dbbff78be8b20b74af34a", region: Region::En, version: "15.7.0" }];

#[cfg(target_arch = "x86_64")]
const BUILDS: &[Build] = &[Build { id: "11b681f0f4ade956a112e09769917aed4d6c2b0e", region: Region::En, version: "15.7.0" }];

#[cfg(target_arch = "arm")]
const BUILDS: &[Build] = &[Build { id: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e", region: Region::En, version: "15.7.0" }];

#[cfg(target_arch = "x86")]
const BUILDS: &[Build] = &[Build { id: "5dceb1d1188b0bede090e70987aa823161a08844", region: Region::En, version: "15.7.0" }];

const OPTIONS: &str = "GatyaData_Option_SetE.tsv";
const TEXTS: &str = "localizable.tsv";
const LANGUAGE: &str = "※Language can be changed as often as you desire.\n※All data exists locally, no download is needed.\n※This process will not delete your Save Data.";

pub const PATCH: Patch = Patch {
    name: "Offline",
    required: true,
    permissions: &[Permission::Remove("android.permission.INTERNET")],
    downloads: true,
    editable: true,
    edits: &[
        Edit { file: OPTIONS, key: "19", column: 2, value: "255" },
        Edit { file: OPTIONS, key: "22", column: 2, value: "235" },
        Edit { file: OPTIONS, key: "26", column: 2, value: "260" },
        Edit { file: TEXTS, key: "purchase_unable_android", column: 1, value: "Offline version does not support In-App Purchases" },
    ],
    strings: &[
        Text { name: "language_popup_en", value: LANGUAGE },
        Text { name: "language_popup_de", value: LANGUAGE },
        Text { name: "language_popup_es", value: LANGUAGE },
        Text { name: "language_popup_fr", value: LANGUAGE },
        Text { name: "language_popup_it", value: LANGUAGE },
        Text { name: "language_popup_th", value: LANGUAGE },
    ],
    builds: BUILDS,
    ..Patch::DEFAULT
};

proxy::patch!(PATCH, transport::install);
