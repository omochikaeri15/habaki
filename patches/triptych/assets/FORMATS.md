# Formats
These files let a mod give each Empire of Cats chapter its own stages and its own rules.

The patch reads them when they are there. A chapter without its own files plays the shared ones, and a chapter `eoc.tsv` leaves out keeps the game's rules.

## Stage files
Each chapter looks for its own copy of a stage file first, and opens the shared one only when there is none. The copies use the same format as the shared files they replace, plus the magnification column described below.

| Shared file | Chapter 1 | Chapter 2 | Chapter 3 |
|---|---|---|---|
| `stage00.csv` to `stage46.csv` | `stage00_00.csv` to `stage00_46.csv` | `stage01_00.csv` to `stage01_46.csv` | `stage02_00.csv` to `stage02_46.csv` |
| The Moon: `stage47.csv`, `stage49.csv`, `stage50.csv` | `stage00_47.csv` | `stage01_47.csv` | `stage02_47.csv` |
| `stageNormal0.csv` | `stageNormal0_0.csv` | `stageNormal0_1.csv` | `stageNormal0_2.csv` |

- `stageCC_NN.csv` is stage `NN` of chapter `CC`: `00` for chapter 1, `01` for chapter 2, `02` for chapter 3. Stages go from `00` to `47`, and `47` is always the Moon, although the shared Moon files of chapters 2 and 3 are `stage49.csv` and `stage50.csv`.
- `stageNormal0_C.csv` is the map file of chapter `C`, `0` to `2`.
- A chapter's own stage file sets its enemies' strength itself, the way Into the Future stage files do: the tenth column of each enemy line is its magnification in percent, and a twelfth column, when it is not 0, sets the attack magnification apart. The chapter's strength (the game's, or `strength` in `eoc.tsv`) is not applied on top. An enemy line without a magnification, or with 0, keeps the chapter's strength instead.
- A stage that falls back to the shared file keeps the chapter's strength, as in the game.

## eoc.tsv
Sets each chapter's rules. Each line is one chapter. Columns are separated by tabs. Lines starting with `#` are notes and are skipped, and so are empty lines. A line that cannot be read is skipped as a whole and the reason is logged.

`chapter` `cost` `strength` `energy` `cannon`

- `chapter`: `1`, `2` or `3`.
- `cost`: the deploy cost of every cat, in percent: a multiple of 50 from 50 to 1000. The game uses 100, 150 and 200.
- `strength`: the health and attack of every enemy, in percent: a multiple of 10 from 10 to 10000. The game uses 100, 150 and 400. It applies to the stages the chapter plays from the shared files; its own stage files set their own magnification.
- `energy`: energy added to every stage's own cost, from 0 to 999. The game adds 0, 10 and 20.
- `cannon`: seconds added to the Cat Cannon's recharge, from 0 to 999. The game adds 0, 15 and 30. A different value is added on top of what the cannon's upgrades leave, and the recharge never gets shorter than the game allows.

Leave a column out, or write `-`, to keep the game's value. A chapter without a line keeps all of the game's values. When a chapter has two lines, the later one counts.

The game's own values, as in `eoc.tsv` beside this file:

```
# chapter	cost	strength	energy	cannon
1	100	100	0	0
2	150	150	10	15
3	200	400	20	30
```
