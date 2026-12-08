#[cfg(target_os = "android")]
mod cooldown;

use proxy::{Build, Patch, Region, Text};

#[cfg(target_arch = "aarch64")]
const BUILDS: &[Build] = &[Build { id: "d0fb41f0a8376c57634dbbff78be8b20b74af34a", region: Region::En, version: "15.7.0" }];

#[cfg(target_arch = "x86_64")]
const BUILDS: &[Build] = &[Build { id: "11b681f0f4ade956a112e09769917aed4d6c2b0e", region: Region::En, version: "15.7.0" }];

#[cfg(target_arch = "arm")]
const BUILDS: &[Build] = &[Build { id: "0d9a0ca4c0c48a0317b2f07a996910fc587c077e", region: Region::En, version: "15.7.0" }];

#[cfg(target_arch = "x86")]
const BUILDS: &[Build] = &[Build { id: "5dceb1d1188b0bede090e70987aa823161a08844", region: Region::En, version: "15.7.0" }];

const POPUP: &str = "※Language can be changed as often as you desire.\n※This process will not delete your Save Data.";

pub const PATCH: Patch = Patch {
    name: "Polyglot",
    strings: &[
        Text { name: "language_popup_en", value: POPUP },
        Text { name: "language_popup_de", value: POPUP },
        Text { name: "language_popup_es", value: POPUP },
        Text { name: "language_popup_fr", value: POPUP },
        Text { name: "language_popup_it", value: POPUP },
        Text { name: "language_popup_th", value: POPUP },
    ],
    sdk: Some(24),
    builds: BUILDS,
    ..Patch::DEFAULT
};

proxy::patch!(PATCH, cooldown::install);
