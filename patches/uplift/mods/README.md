# Mod files
Uplift has no files of its own. Normal cats take Catseyes once two of the game's files say so. Start from the game's own copies and change only what is listed here: a mod file replaces the whole file, so a copy holding only these lines would drop every other cat's data.

Each Catseye raises a cat's level cap by one; XP still pays for the level itself, as for every other cat.

## `unitbuy.csv`
One row per cat, the row number being the cat's ID (row 0 is the Cat). Normal cats are rows 0 to 8 and 643 (Superfeline). Columns count from 0. In each Normal cat's row:

| Column | Game's value | Set to |
|---|---|---|
| 49 | `-1` | `20`, the level where Catseyes take over from XP |
| 50 | `20` | the new highest level, such as `50` |

- XP takes a cat up to column 18 (`20` on Normal cats), then Catseyes take over. Column 49 has to be at or below column 18, or the cat stops there, and at least 20, because the game reads no Catseye rule below level 20.
- To switch to Catseyes later, raise columns 18 and 49 together, for example both to `30`.
- Column 56 is the cat's Catseye group, `0` on every Normal cat. Change it only to give some Normal cats different Catseyes from the others.

## `unititempowerup.json`
Every entry under `data` is a Catseye rule. Its key is `group × 10 + rarity + 1`, the group being the cat's column 56 and the rarity its column 13 (`0` for Normal). Normal cats in group 0 use key `"1"`, which the game's file doesn't have. Add it beside the entries already there:

```json
"1": {
  "a": [
    { "catseye": [50, 54, 58], "max": 45, "value": 1 },
    { "catseye": [50, 54, 58], "max": 50, "value": 2 }
  ]
}
```

- Each object in `a` is one step. A cat uses the first step whose `max` is above its current level; past the last one, it takes no more Catseyes.
- `catseye` lists the Catseyes the step accepts, by item ID: `50` Special, `51` Rare, `52` Super Rare, `53` Uber Rare, `54` Legend, `58` Dark.
- `value` is the number of Catseyes per level.
- A key ending in `0` (`group × 10`) covers every cat in that group whatever its rarity, and wins over the group's other keys. Group 0 also holds a Super Rare cat, so use `"1"`, not `"0"`.

## Other files
- `unitlevel.csv` needs no change: a Normal cat's stats grow by the same step up to level 60 and by half that step after.
- The Catseyes' own descriptions still say they work on non-Normal cats. That text is in `GatyaitemName_en.csv`.
