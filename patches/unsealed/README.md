# Unsealed
Lets the cat game run on packs that were changed in place. The game normally checks its own data against hashes and sizes it carries, and quietly refuses or skips anything that differs; this patch turns those checks off.

With it, a mod's files can replace the game's own copies inside its packs, instead of sitting beside them as second copies in DownloadLocal. A mod can do the same things either way; unsealed packs only save the space of the duplicates.

Pack it together with other patches, e.g. `cargo pack offline unsealed`.

## Targets
| Version | Region | Architectures |
|---|---|---|
| 15.7.0 | EN | `arm64`, `armv7`, `x86_64`, `x86` |

Required: it is never installed on any other build, and if its checks cannot be turned off the game shows a message and closes, rather than run on packs it would refuse.
