# Commands

### cargo compile
Builds every patch in `patches/` for `arm64` and `x86_64` with the Android NDK, checks that each one is a valid patch library, and writes it to `compiled/<patch>/<abi>.so` (`arm64-v8a.so`, `x86_64.so`).

### cargo compile <patch...>
Same as `cargo compile`, for the named patches only, e.g. `cargo compile passthrough`.
