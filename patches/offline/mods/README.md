# Formats
Mod files for the offline schedule, the mailbox, the news and the boosts. Each is optional; without it, the patch generates its area itself.

Columns are tab-separated. Lines starting with `#` and empty lines are skipped. A line that cannot be read is skipped too, and listed in a message at the main menu. A file replaces its whole area; an empty file runs nothing. A `default` line keeps the area and adds to it (see Default). `boost.tsv` is the exception (see there).

## When
Lines of `banner.tsv`, `event.tsv`, `mission.tsv`, `bonus.tsv`, `login.tsv`, `gift.tsv` and `news.tsv` start with `repeat` and `when`.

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

## Default
`banner.tsv`, `event.tsv`, `mission.tsv`, `bonus.tsv` and `login.tsv` take one more line:

`repeat` `when` `default`

While it runs, the patch generates that file's area as it does without the file, and the file's other lines run on top. Without it, only the file's lines run. It takes no hours.

- `banner.tsv`: a `banner` line takes its slot from the generated banner there, Legend in `4` and Platinum in `5` included. `capsule` lines keep their positions and the generated capsules follow them. The normal gacha is on, so `normal` adds nothing.
- `event.tsv`, `mission.tsv`: the lines run beside the generated ones.
- `bonus.tsv`: the lines run beside the generated bonuses. The starter special also comes now and then by itself, on slots `0` to `3` and those of every `special` line.
- `login.tsv`: the lines run beside the generated login rewards; one listed in the file runs by its line.
- Collabs run when `banner.tsv` and `event.tsv` are each either missing or running a `default` line.

## banner.tsv
Replaces every banner and capsule, the normal gacha included (see `normal`).

`repeat` `when` `type` ...

- `banner` `slot` `set` `rates` `text` `draw`
  - `slot`: `0` to `5`, any banner in any slot; the game shows at most six rare banners at once. Without `banner.tsv` the patch runs four banners in `0` to `3`, Legend in `4` and Platinum in `5`; with it only its lines run, so Legend and Platinum need lines of their own. Two lines running in one slot at once show only the later one in the file.
  - `set`: set ID.
  - `rates`: optional. Normal, rare, super rare, uber rare and legend rare out of 10000, comma-separated. Empty or `-` is `0,7000,2500,500,0`.
  - `text`: optional. The line under the banner. Empty or `-` is none.
  - `draw`: optional. Empty, `-` or `plain` is an ordinary banner. `guaranteed`: an 11-draw always gives an Uber Rare. `stepup`: a step-up banner. `guaranteed:3`: ordinary, then guaranteed for the line's last 3 days.
- `capsule` `position` `set` `rates`: an event capsule, paid with special items. `position` counts from `0`.
- `none` `text`: the gacha is off, the normal gacha included, and held tickets are hidden. `text` is optional and replaces "This mod does not support the gacha system."
- `normal`: the normal gacha is on.

## event.tsv
Replaces every stage event. Without it, five to ten random events run beside the regular ones.

`repeat` `when` `ids`

- `ids`: comma-separated IDs, mostly stage map IDs, switched on together.

The stage list orders maps by the game's own `Map_option.csv`; Challenge Battle always shows last. The list holds at most 500 maps at once, every kind together; past that the game leaves maps out, collaboration maps first.

The Event Calendar lists a stage only when the game's own `All_day_event.tsv` has a line for it: name, map ID, `1` for a red name or `0`, and the category (`0` Cat Unit, `1` Evolution, `2` Cat Food, `3` Item, `4` XP, `5` Evolve Material, `6` Talent Orb, `7` Cat Ticket, `8` Event Ticket, `-1` none). A mod that adds stages can ship its own copy of that file.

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
Replaces the seasonal and collab login rewards. Kept beside it: Meow Meow Day on the 22nd, the Meow-nesday gift, the welcome back rewards and the Officers' Club stamps (`boost.tsv` switches them).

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
- `title`: the gift's name. `body`: optional, the text under it; `<br>` starts a new line. Lines do not wrap on their own.
- `icon`: optional, the gift's picture. Empty or `-` is the game's own: one reward shows its own picture, several show a bag. Items have their own pictures; every cat and true form shares one cat picture, and orbs show a bag. Otherwise a reward without `amount` whose picture it takes (`item:203`, or `unit:43` for the cat picture), or `picture:` and the number in `img045_<number>_en.png` (`picture:72` is a question mark, the 900s are bundles).

A gift naming an item, cat or orb the game doesn't have is skipped. A picture the game doesn't have is ignored.

## news.tsv
Shows notices at the main menu. Without it, none show.

`repeat` `when` `title` `body` `shows`

- Each run of a line is one notice, counted as in `gift.tsv`. It opens when the main menu does and closes with its X; several open one after another, in file order. A changed line is a new notice.
- `title`: the heading. `body`: optional, the text under it; `<br>` starts a new line. Empty or `-` is none.
- `shows`: optional. How many visits to the main menu open the notice. Empty or `-` is `1`; `0` is every visit. The count is kept in the save.

## boost.tsv
On and off switches. A switch that isn't listed, or the whole file missing, is `on`.

`boost` `on` or `off`

- `club`: the Officers' Club. `on`: Buy Gold Pass gives 30 days, Renew in the last 3 days adds 30 more, and members get its login stamps. `off`: that button shows "This mod does not support the officers club system." and there is no club.
- `ad`: rewarded ads. `on`: rewards without the ad. `off`: no ad rewards.
- `ticket`: the daily Cat Ticket. `on`: one at the first login after midnight. `off`: none.
- `meowmeow`: the Rare Ticket and the Leadership on the 22nd of each month.
- `wednesday`: the Leadership every Wednesday.
- `comeback`: the welcome back stamps and rewards.
- `collab`: the collabs the patch runs now and then, with their banners, capsules, stages and login rewards. `off`: none run. A `banner.tsv` or `event.tsv` without a running `default` line turns them off either way.
- `collab:<name>`: one collab. `off`: it never comes up. Names: `android-os`, `baki`, `betakkuma`, `bikkuriman`, `crash-fever`, `demon-slayer`, `evangelion`, `fate-stay-night-heavens-feel`, `final-boss-strikes`, `godzilla`, `hatsune-miku`, `madoka-magica`, `mentiori`, `merc-storia`, `metal-slug`, `neo-mushroom-garden`, `pac-man`, `pikotaro`, `pokopang`, `power-pro-baseball`, `princess-punt`, `ranma-1/2`, `river-city`, `rurouni-kenshin`, `shakurel`, `shoumetsu-toshi`, `sonic`, `street-fighter`, `survive-mola-mola`, `tower-of-saviors`, `world-trigger`.
- `season:<name>`: one season, with its banners, capsules, stages, missions and login rewards. Names: `new-year`, `lunar-new-year`, `spring`, `easter`, `rainy-season`, `june-bride`, `summer`, `halloween`, `christmas`.
- `fest`: the fest banners. `off`: their turns go to ordinary banners.
- `report`: the message at the main menu that lists lines the patch could not read. `off`: no message.

The collab, season and fest switches act on what the patch generates; a line in `banner.tsv`, `event.tsv` or `login.tsv` runs whatever they say.

## Event Calendar pictures
Optional. The calendar shows each category as a colored pill with its name. A mod can supply pictures instead, 200 by 65 pixels: `category_icon00_en.png` to `category_icon08_en.png` for the nine categories above, plus `category_icon00_get_en.png` and `category_icon01_get_en.png` for a cat or an evolution the player already has. Another language uses its own code in place of `en`, or the `en` file when it has none. A category without a picture keeps its pill.

## Examples
`banner.tsv`, `event.tsv`, `mission.tsv`, `bonus.tsv`, `login.tsv`, `gift.tsv`, `news.tsv` and `boost.tsv` in `examples/`.
