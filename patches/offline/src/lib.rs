#[cfg(target_os = "android")]
mod common;
#[cfg(any(target_os = "android", test))]
mod domains;

use proxy::{Build, Edit, Language, Patch, Permission, Region, Text};

#[cfg(target_os = "android")]
use domains::requests::transport;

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

const LANGUAGES: &[Language] = &[Language::En];

pub const PATCH: Patch = Patch {
    name: "Offline",
    required: true,
    permissions: &[Permission::Remove("android.permission.INTERNET"), Permission::Remove("com.google.android.gms.permission.AD_ID")],
    downloads: LANGUAGES,
    trim: true,
    edits: &[
        Edit { file: OPTIONS, key: "19", column: 2, value: "255" },
        Edit { file: OPTIONS, key: "22", column: 2, value: "235" },
        Edit { file: OPTIONS, key: "26", column: 2, value: "260" },
        Edit { file: TEXTS, key: "purchase_unable_android", column: 1, value: "Offline version does not support In-App Purchases" },
        Edit { file: TEXTS, key: "restart_overwrite", column: 1, value: "Do you want to use the Restart pack?<br><color=255,0,0>※ Using the Restart pack will overwrite existing play progress.<br>※If you do not use it, the Restart pack will be lost.</color>" },
        Edit { file: TEXTS, key: "restart_reflect", column: 1, value: "The Restart pack has been used!<br>Empire of Cats has been fully cleared!<br>Capsule Tickets received!" },
        Edit { file: TEXTS, key: "restart_item", column: 1, value: "<flash>Restart Pack Received!</flash><br>Empire of Cats Ch. 3 Cleared!<br>13 Cat Units Received!<br>10 Cat Tickets Received!<br>1 Rare Ticket Received!" },
    ],
    metas: &[
        Text { name: "firebase_analytics_collection_deactivated", value: "true" },
        Text { name: "firebase_messaging_auto_init_enabled", value: "false" },
        Text { name: "com.google.android.gms.ads.DELAY_APP_MEASUREMENT_INIT", value: "true" },
    ],
    sdk: Some(24),
    builds: BUILDS,
    ..Patch::DEFAULT
};

proxy::patch!(PATCH, transport::install);
