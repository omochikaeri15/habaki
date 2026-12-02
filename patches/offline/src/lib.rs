#[cfg(target_os = "android")]
mod ads;
#[cfg(target_os = "android")]
mod bundle;
#[cfg(target_os = "android")]
mod calendar;
#[cfg(target_os = "android")]
mod catalog;
#[cfg(target_os = "android")]
mod club;
#[cfg(target_os = "android")]
mod jni;
#[cfg(target_os = "android")]
mod language;
#[cfg(target_os = "android")]
mod overrides;
#[cfg(target_os = "android")]
mod random;
#[cfg(target_os = "android")]
mod schedule;
#[cfg(target_os = "android")]
mod server;
#[cfg(target_os = "android")]
mod sign;
#[cfg(target_os = "android")]
mod table;
#[cfg(target_os = "android")]
mod transport;
#[cfg(target_os = "android")]
mod varargs;

use proxy::{Build, Edit, File, Patch, Permission, Region};

#[cfg(target_arch = "aarch64")]
const BUILDS: &[Build] = &[Build { id: "d0fb41f0a8376c57634dbbff78be8b20b74af34a", region: Region::En, version: "15.7.0" }];

#[cfg(target_arch = "x86_64")]
const BUILDS: &[Build] = &[Build { id: "11b681f0f4ade956a112e09769917aed4d6c2b0e", region: Region::En, version: "15.7.0" }];

const OPTIONS: &str = "GatyaData_Option_SetE.tsv";

const PATCH: Patch = Patch {
    name: "Offline",
    required: true,
    permissions: &[Permission::Remove("android.permission.INTERNET")],
    downloads: true,
    files: &[File { name: "nyanko-service-prd.pem", content: include_bytes!("../data/server.pub.pem") }],
    edits: &[
        Edit { file: OPTIONS, key: "19", column: 2, value: "255" },
        Edit { file: OPTIONS, key: "22", column: 2, value: "235" },
        Edit { file: OPTIONS, key: "26", column: 2, value: "260" },
    ],
    assets: &["event.tsv", "banner.tsv", "login.tsv", "club.tsv"],
    builds: BUILDS,
};

proxy::patch!(PATCH, transport::install);
