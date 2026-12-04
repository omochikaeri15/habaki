# Ferry
Moves the cat game's save in and out through Android's file picker. The game's data transfer button, under the title screen's options, opens a built-in page instead of the game's own: Export to… writes the current save to a file you choose, and Import from… replaces the save with one you pick and restarts the game. The replaced save stays beside the new one as `SAVE_DATA.bak`, and Back to the title screen leaves the page. Saves from another region and damaged files are refused. A save from a newer game version, such as a test save from a save editor, is taken only after a warning and a press on Import anyway, and is marked as this version so the game opens it. The button works without a connection, and the game's own transfer pages are never used, so a mod that edits them changes nothing here.

Where Android's file picker can't be used, exports go to the Download folder and imports are read from `SAVE_DATA` in the game's folder under `Android/data`; the page says where.

A separate, optional patch, not part of the usual pack: add it only when you want it, e.g. `cargo pack offline unsealed polyglot ferry`, or pack it on its own with `cargo pack ferry`.

## Targets
| Version | Region | Architectures |
|---|---|---|
| 15.7.0 | EN | `arm64`, `armv7`, `x86_64`, `x86` |

Not required: on any other build it is skipped with a message, and the data transfer button works as before.
