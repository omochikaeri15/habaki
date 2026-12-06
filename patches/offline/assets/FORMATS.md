# Formats
Mod files for the offline schedule, the mailbox and the boosts. Each is optional; without it, the patch generates its area itself.

Columns are tab-separated. Lines starting with `#` and empty lines are skipped. A file replaces its whole area; an empty file runs nothing. `boost.tsv` is the exception (see there).

## When
Lines of `banner.tsv`, `event.tsv`, `mission.tsv`, `bonus.tsv`, `login.tsv` and `gift.tsv` start with `repeat` and `when`.

| repeat | when | runs |
|---|---|---|
| `once` | `20261201-20261215` | between the two dates |
| `yearly` | `1201-1225` | every year, between the two month-days |
| `monthly` | `1-7` | every month, between the two days |
| `weekly` | `sat,sun` | on those weekdays: `sun`, `mon`, `tue`, `wed`, `thu`, `fri`, `sat` |
| `always` | `-` | always |

`when` can end with hours after a space: `HH:MM-HH:MM`, comma-separated, end excluded, `24:00` allowed, within one day.

| repeat | when | runs |
|---|---|---|
| `weekly` | `sat,sun 11:00-14:00` | Saturdays and Sundays, 11:00 to 14:00 |
| `always` | `- 07:00-11:00,19:00-23:00` | every morning and evening |
| `monthly` | `1-7 12:00-12:02` | 12:00 to 12:02 on days 1 to 7 |

Other hours on other days need one line each. Days change at 11:00, or at midnight on lines with hours. Times are the device's.

## banner.tsv
Replaces every banner and capsule, the normal gacha included (see `normal`).

`repeat` `when` `type` ...

- `banner` `slot` `set` `rates` `text`
  - `slot`: `0` to `5`, any banner in any slot; the game shows at most six rare banners at once. Without `banner.tsv` the patch runs four banners in `0` to `3`, Legend in `4` and Platinum in `5`; with it only its lines run, so Legend and Platinum need lines of their own. Two lines running in one slot at once show only the later one in the file.
  - `set`: set ID.
  - `rates`: optional. Normal, rare, super rare, uber rare and legend rare out of 10000, comma-separated. Empty or `-` is `0,7000,2500,500,0`.
  - `text`: optional. The line under the banner.
- `capsule` `position` `set` `rates`: an event capsule, paid with special items. `position` counts from `0`.
- `none` `text`: the gacha is off, the normal gacha included, and held tickets are hidden. `text` is optional and replaces "This mod does not support the gacha system."
- `normal`: the normal gacha is on.

## event.tsv
Replaces every stage event. Without it, five to ten random events run beside the regular ones.

`repeat` `when` `ids`

- `ids`: comma-separated IDs, mostly stage map IDs, switched on together.

## mission.tsv
Replaces the monthly, yearly and random mission sets. An event's own missions stay with it.

`repeat` `when` `ids`

- `ids`: comma-separated mission IDs. `9000` and up are event missions, `17000` to `17008` monthly ones.

## bonus.tsv
Replaces Meow-nesday, the random bonuses and the starter special. Without it: Meow-nesday every Wednesday, half energy and treasure chance up now and then, half XP rarely, the starter special now and then.

`repeat` `when` `bonus` `maps`

- `bonus`:
  - `meownesday`: the Wednesday package: half XP on one unit, half energy on its stages, treasure chance up on the story chapters.
  - `energy`: half energy on `maps`.
  - `xp`: half-price upgrades. No `maps`.
  - `treasure`: treasure chance up on `maps`.
  - `special` `slots`: the starter special, offered while the line runs until it is used. After use it returns on the line's next run: the next day for `weekly` and `always`, the next window for a line with hours. `slots`: optional, the comma-separated banner slots `0` to `5` that get it (see `banner.tsv`); empty or `-` is `0,1,2,3`. The slots of every `special` line count together. Without `banner.tsv`, `4` and `5` put it on Legend and Platinum.
- `maps`: optional. Comma-separated stage map IDs; `-1`, `-2` and `-3` are the Empire of Cats, Into the Future and Cats of the Cosmos chapters. Empty is the stages Meow-nesday uses.

## login.tsv
Replaces the seasonal and collab login rewards. Always kept: Meow Meow Day on the 22nd, the Meow-nesday gift, the welcome back rewards and the Officers' Club stamps.

`repeat` `when` `login`

- `login`: login reward ID, `900` to `999` or `35000` and up.

## gift.tsv
Fills the mailbox. Without it, the mailbox is empty.

`repeat` `when` `rewards` `title` `body` `icon`

- Each run of a line is one gift, kept until claimed or until the run ends: one per day for `weekly`, one per occurrence for `monthly` and `yearly`, one in all for `once` and `always`, one per window for a line with hours.
- `rewards`: comma-separated `kind:id:amount`. `amount` is optional, 1 when left out.
  - `item`: an item by server ID, the `SeverID` column of `Gatyaitembuy.csv`: `200` Cat Food, `202` Cat Ticket, `203` Rare Ticket.
  - `unit`: a cat by unit ID. No `amount`. A cat already owned is unchanged.
  - `form`: a cat's true form by unit ID. No `amount`.
  - `orb`: talent orbs by their place in `equipmentlist.json`, from `0`.
- `title`: the gift's name. `body`: optional, the text under it; `<br>` starts a new line.
- `icon`: optional, the gift's picture. Empty or `-` is the game's own: one reward shows its own picture, several show a bag. Items have their own pictures; every cat and true form shares one cat picture, and orbs show a bag. Otherwise a reward without `amount` whose picture it takes (`item:203`, or `unit:43` for the cat picture), or `picture:` and the number in `img045_<number>_en.png` (`picture:72` is a question mark, the 900s are bundles).

A gift naming an item, cat or orb the game doesn't have is skipped. A picture the game doesn't have is ignored.

## boost.tsv
On and off switches. A switch that isn't listed, or the whole file missing, is `on`.

`boost` `on` or `off`

- `club`: the Officers' Club. `on`: Buy Gold Pass gives 30 days, Renew in the last 3 days adds 30 more, and members get its login stamps. `off`: that button shows "This mod does not support the officers club system." and there is no club.
- `ad`: rewarded ads. `on`: rewards without the ad. `off`: no ad rewards.
- `ticket`: the daily Cat Ticket. `on`: one at the first login after midnight. `off`: none.

## Examples
`banner.tsv`, `event.tsv`, `mission.tsv`, `bonus.tsv`, `login.tsv`, `gift.tsv` and `boost.tsv` beside this file.
