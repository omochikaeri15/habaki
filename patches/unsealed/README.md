# Unsealed
Turns off the cat game's hash and size checks on its own packs and lists, so packs changed in place are accepted. Mod files can then replace the game's copies inside its packs instead of being added beside them.

It also stops reading the enemy name list (`Enemyname.tsv`) at the last enemy the game version has, the way the game already does with its other enemy files. A longer list, such as one taken from a newer version, is cut short instead of writing past the end of the game's table.

## Targets
| Version | Region | Architectures |
|---|---|---|
| 15.7.0 | EN | `arm64`, `armv7`, `x86_64`, `x86` |

On any other game version, or if one of these changes can't be made, the game shows a message and closes.
