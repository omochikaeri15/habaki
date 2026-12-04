# Probe
A patch that changes nothing. It loads in place of the game's native library and hands everything over to it.

Use it to check that a game build loads patches at all, before porting anything else to that build.

## Targets
| Version | Region | Architectures |
|---|---|---|
| 15.7.0 | EN | `arm64`, `armv7`, `x86_64`, `x86` |

Not required: on any other build it is skipped with a message, and the game stays vanilla.
