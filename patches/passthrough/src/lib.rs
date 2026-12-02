use proxy::{Build, Patch, Region};

#[cfg(target_arch = "aarch64")]
const BUILDS: &[Build] = &[Build { id: "d0fb41f0a8376c57634dbbff78be8b20b74af34a", region: Region::En, version: "15.7.0" }];

#[cfg(target_arch = "x86_64")]
const BUILDS: &[Build] = &[Build { id: "11b681f0f4ade956a112e09769917aed4d6c2b0e", region: Region::En, version: "15.7.0" }];

const PATCH: Patch = Patch { name: "Pass-through", required: false, permissions: &[], downloads: false, files: &[], edits: &[], assets: &[], builds: BUILDS };

proxy::patch!(PATCH, |_, _| true);
