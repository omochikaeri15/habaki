#[cfg(target_os = "android")]
mod account;
#[cfg(target_os = "android")]
mod admob;
#[cfg(target_os = "android")]
mod ads;
#[cfg(target_os = "android")]
mod agenda;
#[cfg(target_os = "android")]
mod billing;
#[cfg(target_os = "android")]
mod boost;
#[cfg(target_os = "android")]
mod bundle;
#[cfg(target_os = "android")]
mod calendar;
#[cfg(target_os = "android")]
mod calls;
#[cfg(target_os = "android")]
mod catalog;
#[cfg(target_os = "android")]
mod club;
#[cfg(target_os = "android")]
mod control;
#[cfg(target_os = "android")]
mod downloader;
#[cfg(target_os = "android")]
mod firebase;
#[cfg(target_os = "android")]
mod frame;
#[cfg(target_os = "android")]
mod gacha;
#[cfg(target_os = "android")]
mod gifts;
#[cfg(target_os = "android")]
mod inquiry;
#[cfg(target_os = "android")]
mod language;
#[cfg(target_os = "android")]
mod mailbox;
#[cfg(target_os = "android")]
mod network;
#[cfg(target_os = "android")]
mod news;
#[cfg(target_os = "android")]
mod overrides;
#[cfg(target_os = "android")]
mod page;
#[cfg(any(target_os = "android", test))]
mod payload;
#[cfg(target_os = "android")]
mod prefs;
#[cfg(target_os = "android")]
mod random;
#[cfg(target_os = "android")]
mod report;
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
mod tickets;
#[cfg(target_os = "android")]
mod transport;
#[cfg(target_os = "android")]
mod verify;
#[cfg(target_os = "android")]
mod vfs;
#[cfg(target_os = "android")]
mod webview;

use proxy::{Build, Edit, Language, Patch, Permission, Region, Text};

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

pub(crate) const LANGUAGES: &[Language] = &[Language::En];

pub const PATCH: Patch = Patch {
    name: "Offline",
    required: true,
    permissions: &[Permission::Remove("android.permission.INTERNET"), Permission::Remove("com.google.android.gms.permission.AD_ID")],
    downloads: LANGUAGES,
    edits: &[
        Edit { file: OPTIONS, key: "19", column: 2, value: "255" },
        Edit { file: OPTIONS, key: "22", column: 2, value: "235" },
        Edit { file: OPTIONS, key: "26", column: 2, value: "260" },
        Edit { file: TEXTS, key: "purchase_unable_android", column: 1, value: "Offline version does not support In-App Purchases" },
    ],
    metas: &[
        Text { name: "firebase_analytics_collection_deactivated", value: "true" },
        Text { name: "firebase_messaging_auto_init_enabled", value: "false" },
        Text { name: "com.google.android.gms.ads.DELAY_APP_MEASUREMENT_INIT", value: "true" },
    ],
    builds: BUILDS,
    ..Patch::DEFAULT
};

proxy::patch!(PATCH, transport::install);
