# Antinag
Stops the cat game from asking for permission to send notifications on its own. The game normally asks by itself, at times over and over; with this patch it never asks. Notifications can still be turned on in Android's app settings for the game.

Pack it together with other patches, e.g. `cargo pack offline antinag`.

## Targets
| Version | Region | Architectures |
|---|---|---|
| 15.7.0 | EN | `arm64`, `armv7`, `x86_64`, `x86` |

Not required: on any other build it is skipped with a message, and the game keeps asking.
