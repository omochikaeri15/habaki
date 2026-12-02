# Formats
These files let a mod decide the offline schedule instead of leaving it to chance.

Put them in a `DownloadLocal` mod. The patch reads `banner.tsv`, `event.tsv`, `login.tsv` and `club.tsv` when they are there, and makes the rest up on its own when they are not.

Each line is one entry. Columns are separated by tabs. Lines starting with `#` are notes and are skipped, and so are empty lines.

## When
The first two columns of every line in `banner.tsv`, `event.tsv` and `login.tsv` say when it runs.

| repeat | when | runs |
|---|---|---|
| `once` | `20261201-20261215` | from the first date to the last, once |
| `yearly` | `1201-1225` | every year, from the first month and day to the last |
| `monthly` | `1-7` | every month, from the first day to the last |
| `weekly` | `sat,sun` | on those weekdays: `sun`, `mon`, `tue`, `wed`, `thu`, `fri`, `sat` |
| `always` | `-` | all the time |

Days change at 11:00, like the game's own events. Dates are the device's.

## banner.tsv
Replaces the random banners and the random collabs. Seasonal banners and the two permanent capsules still run, and fill any slot the file leaves empty.

`repeat` `when` `type` ...

- `banner` `slot` `set` `rates`
  - `slot` is where the banner shows: `0`, `1` or `2` for the three running banners, `4` and `5` for the permanent spots.
  - `set` is the banner's set ID from the game's data.
  - `rates` is optional: five numbers separated by commas, out of 10000, for normal, rare, super rare, uber rare and legend rare. Leave it out for `0,7000,2500,500,0`.
- `capsule` `position` `set` `rates`
  - An event capsule, the kind paid with special items. `position` is its place in the list, from `0`.
- `none`
  - Turns the gacha off while it runs, with "This mod does not support the gacha system."

## event.tsv
Replaces the random events and the random collabs. The regular weekly, monthly and yearly events, the seasonal events and the periodic ones still run.

`repeat` `when` `ids`

- `ids` is one or more IDs separated by commas. Most are stage map IDs. They are switched on together.

## login.tsv
Replaces the seasonal and collab login rewards.

`repeat` `when` `login`

- `login` is a login reward ID from the game's data, from `35000` up.

## club.tsv
Says whether the Officers' Club can be used.

`allowed` `yes` or `no`

- `yes`: the button that normally offers to buy the club turns it on and off instead.
- `no`: that button shows "This mod does not support the officers club system." and the club stays off.

Without the file, the club is allowed.

## Examples
`banner.tsv`, `event.tsv`, `login.tsv` and `club.tsv` beside this file show every form.
