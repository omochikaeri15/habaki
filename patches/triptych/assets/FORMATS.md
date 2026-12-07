# Formats
Files that give each Empire of Cats chapter its own stages and rules. Each is optional; without it, the chapter uses the shared files and the game's rules.

## Stage files
A chapter opens its own copy of a stage file first and the shared one when it has none. Copies use the shared files' format.

| Shared file | Chapter 1 | Chapter 2 | Chapter 3 |
|---|---|---|---|
| `stage00.csv` to `stage46.csv` | `stage00_00.csv` to `stage00_46.csv` | `stage01_00.csv` to `stage01_46.csv` | `stage02_00.csv` to `stage02_46.csv` |
| The Moon: `stage47.csv`, `stage49.csv`, `stage50.csv` | `stage00_47.csv` | `stage01_47.csv` | `stage02_47.csv` |
| `stageNormal0.csv` | `stageNormal0_0.csv` | `stageNormal0_1.csv` | `stageNormal0_2.csv` |

- `stageCC_NN.csv`: stage `NN` (`00` to `47`, `47` is the Moon) of chapter `CC` (`00` to `02`).
- `stageNormal0_C.csv`: the map file of chapter `C` (`0` to `2`).
- In a chapter's own stage file, the tenth column of an enemy line is its magnification in percent, and a non-zero twelfth column sets attack separately, as in Into the Future. The chapter's `strength` is not applied. A line without a magnification, or with 0, uses the chapter's `strength`.
- A chapter's own stage file gives the enemy base the health written in it, as it is; the chapter's `base` is not applied.
- Stages played from the shared files use the chapter's `strength` and `base`.

## eoc.tsv
One line per chapter. Columns are tab-separated. Lines starting with `#` and empty lines are skipped. An unreadable line is skipped, logged and, with the offline patch, listed in a message at the main menu. With two lines for a chapter, the later one counts.

`chapter` `cost` `strength` `base` `energy` `cannon`

- `chapter`: `1`, `2` or `3`.
- `cost`: deploy cost in percent, a multiple of 50 from 50 to 1000. The game uses 100, 150, 200.
- `strength`: enemy health and attack in percent, a multiple of 10 from 10 to 10000. The game uses 100, 150, 400.
- `base`: the enemy base's health in percent of the stage's base health, a multiple of 10 from 10 to 10000. The game uses 100, 200, 300. Only for stages played from the shared files; not during an outbreak, where the game uses the stage's base health as it is.
- `energy`: energy added to each stage's cost, 0 to 999. The game adds 0, 10, 20.
- `cannon`: seconds added to the Cat Cannon's recharge, 0 to 999. The game adds 0, 15, 30. Added after the cannon's upgrades; the recharge never goes below the game's minimum.

An empty column or `-` keeps the game's value. A chapter without a line keeps all of them. The game's values, as in `eoc.tsv` beside this file:

```
# chapter	cost	strength	base	energy	cannon
1	100	100	100	0	0
2	150	150	200	10	15
3	200	400	300	20	30
```
