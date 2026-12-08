# Ferry
Exports and imports the cat game's save through Android's file picker.

- The data transfer button (title screen, options) opens a built-in page instead of the game's.
- "Export to…" writes the current save to a chosen file.
- "Import from…" replaces the save with a chosen file and restarts the game. The previous save is kept as `SAVE_DATA.bak`.
- "Restore backup", shown when `SAVE_DATA.bak` exists, swaps the save with the backup and restarts the game. Pressing it again swaps them back.
- Saves from another region and damaged files are refused.
- A save from a newer game version is imported only after a warning and Import anyway, and is marked as this version.
- Without the file picker, exports go to Download and imports are read from `SAVE_DATA` in the game's folder under `Android/data`. Before Android 10, exports go to that folder too.
- Works without a connection.
- A mod file can turn the built-in page off, which brings back the game's own transfer page: `mods/README.md`.

## Targets
| Version | Region | Architectures |
|---|---|---|
| 15.7.0 | EN | `arm64`, `armv7`, `x86_64`, `x86` |

On any other game version, the game runs without it and shows a message saying so.
