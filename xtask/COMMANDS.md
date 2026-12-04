# Commands

### cargo compile
Builds every patch in `patches/` for `arm64`, `armv7`, `x86_64` and `x86` with the Android NDK, checks that each one is a valid patch library, and writes it to `compiled/<patch>/<abi>.so`.

### cargo compile <patch...>
Same as `cargo compile`, for the named patches only, e.g. `cargo compile passthrough`.

### cargo pack <patch...>
Builds the named patches the same way, links them together into one library per architecture, and writes a single patch file, `compiled/<patch>.bcx`. Several patches make one modpack, e.g. `cargo pack offline passthrough` writes `compiled/offline+passthrough.bcx`. Hagane installs a `.bcx` like the loose libraries.
