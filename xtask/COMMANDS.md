# Commands

### cargo compile
Builds every patch in `patches/` for `arm64`, `armv7`, `x86_64` and `x86` with the Android NDK, checks that each one is a valid patch library, and writes it to `compiled/<patch>/<abi>.so`.

### cargo compile <patch...>
Same as `cargo compile`, for the named patches only, e.g. `cargo compile probe`.

### cargo pack <patch...>
Builds the named patches the same way, links them together into one library per architecture, and writes a single patch file. One patch is written as `compiled/<patch>.bcx`. Several patches make one modpack, named after the first patch and how many others it holds, e.g. `cargo pack offline unsealed polyglot` writes `compiled/offline+2.bcx`. The file itself lists every patch it holds.

### cargo pack <patch...> --name <file>
Same as `cargo pack`, written as `compiled/<file>.bcx` instead, e.g. `cargo pack offline unsealed polyglot --name offline-full`.
