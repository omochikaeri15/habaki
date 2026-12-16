# Unsealed
Turns off the cat game's hash and size checks on its own packs and lists, so packs changed in place are accepted. Mod files can then replace the game's copies inside its packs instead of being added beside them.

It also keeps enemy data from a newer version of the game from reaching past the end of this version's enemy tables. The enemy name list (`Enemyname.tsv`) stops at the last enemy the game version has, the way the game already does with its other enemy files, and a stage row that names an enemy the game version doesn't have is left out of the stage.

## Targets
| Version | Region | Architectures |
|---|---|---|
| 15.7.0 | EN | `arm64`, `armv7`, `x86_64`, `x86` |

On any other game version, or if one of these changes can't be made, the game shows a message and closes.
