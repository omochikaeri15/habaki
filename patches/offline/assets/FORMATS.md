# Formats
These files let a mod decide the offline schedule instead of leaving it to chance.

The patch reads `banner.tsv`, `event.tsv`, `mission.tsv`, `bonus.tsv`, `login.tsv` and `boost.tsv` when they are there, and makes the rest up on its own when they are not.

Each line is one entry. Columns are separated by tabs. Lines starting with `#` are notes and are skipped, and so are empty lines.

A file that is there takes over its whole area: the patch then runs only what the file lists, and nothing of its own there. A file with no entries runs nothing.

## When
The first two columns of every line in `banner.tsv`, `event.tsv`, `mission.tsv`, `bonus.tsv` and `login.tsv` say when it runs.

| repeat | when | runs |
|---|---|---|
| `once` | `20261201-20261215` | from the first date to the last, once |
| `yearly` | `1201-1225` | every year, from the first month and day to the last |
| `monthly` | `1-7` | every month, from the first day to the last |
| `weekly` | `sat,sun` | on those weekdays: `sun`, `mon`, `tue`, `wed`, `thu`, `fri`, `sat` |
| `always` | `-` | all the time |

Days change at 11:00, like the game's own events. Dates are the device's.

## banner.tsv
Replaces every banner and capsule: the random ones, the collabs, the seasonal ones and the permanent ones. The normal gacha goes too, unless a `normal` line brings it back.

`repeat` `when` `type` ...

- `banner` `slot` `set` `rates` `text`
  - `slot` is where the banner shows: `0` to `3` for the four running banners, `4` and `5` for the permanent spots.
  - `set` is the banner's set ID from the game's data.
  - `rates` is optional: five numbers separated by commas, out of 10000, for normal, rare, super rare, uber rare and legend rare. Leave it out, or write `-`, for `0,7000,2500,500,0`.
  - `text` is optional: the line shown under the banner. Leave it out for none.
- `capsule` `position` `set` `rates`
  - An event capsule, the kind paid with special items. `position` is its place in the list, from `0`.
- `none` `text`
  - Turns the gacha off while it runs, the normal gacha included, and hides the tickets the player holds. `text` is optional: the line shown instead. Leave it out for "This mod does not support the gacha system."
- `normal`
  - Brings the normal gacha back while it runs.

## event.tsv
Replaces every stage event: the random ones, the collabs, the weekly, monthly and yearly ones, the seasonal and the periodic ones. Without the file, five to ten random events run at once beside the regular ones.

`repeat` `when` `ids`

- `ids` is one or more IDs separated by commas. Most are stage map IDs. They are switched on together.

## mission.tsv
Replaces every mission set the patch runs on its own: the monthly and yearly ones and the random ones. Missions that belong to an event's own row stay with that event.

`repeat` `when` `ids`

- `ids` is one or more mission IDs separated by commas, from the game's data: `9000` up for event missions, `17000` to `17008` for the monthly ones.

## bonus.tsv
Replaces Meow-nesday and the random bonuses. Without the file, Meow-nesday runs every Wednesday, half energy and treasure chance up come now and then, and half XP rarely.

`repeat` `when` `bonus` `maps`

- `bonus` is one of:
  - `meownesday`: the Wednesday package, as the game runs it: half XP on one unit, half energy on its stages, treasure chance up on the story chapters.
  - `energy`: half energy on `maps`.
  - `xp`: half price on upgrades. Takes no `maps`.
  - `treasure`: treasure chance up on `maps`.
- `maps` is optional: stage map IDs separated by commas. `-1`, `-2` and `-3` stand for the Empire of Cats, Into the Future and Cats of the Cosmos chapters. Leave it out for the stages Meow-nesday uses.

To have Meow-nesday on the 22nd as well, add a `monthly` `22-22` `meownesday` line. To never have it, leave it out.

## login.tsv
Replaces every login reward the patch adds on its own: the seasonal and collab ones. The everyday gifts stay: Meow Meow Day on the 22nd, the Meow-nesday gift, the welcome back rewards and the Officers' Club stamps.

`repeat` `when` `login`

- `login` is a login reward ID from the game's data: `900` to `999`, or from `35000` up.

## boost.tsv
Turns the Officers' Club, ad rewards and the daily Cat Ticket on or off.

`boost` `on` or `off`

- `club`: the Officers' Club. `on`: the button that offers to buy it turns it on and off instead, and members get its login stamps. `off`: that button shows "This mod does not support the officers club system." and the club stays off.
- `ad`: rewarded ads. `on`: every ad reward is given at once, without an ad. `off`: the game finds no ad to show, so no ad rewards are given.
- `ticket`: the daily Cat Ticket. `on`: one free Cat Ticket every day, at the first login after midnight. `off`: none.

Unlike the other files, a boost this file leaves out stays on, and so does everything without the file.

## Examples
`banner.tsv`, `event.tsv`, `mission.tsv`, `bonus.tsv`, `login.tsv` and `boost.tsv` beside this file show every form.
