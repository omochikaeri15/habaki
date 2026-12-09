# Formats
Files that change how Witch and Eva Angel show in the trait rows, the cat filter and the talent screen. Each is optional.

## witch_s.png, eva_s.png
Art for the Witch and Eva Angel trait icons, drawn in place of the game's in the cat trait rows and the enemy guide. A PNG of any size, scaled to fit the icon; the game's other trait icons are 41 × 41, the size to draw at for a sharp result. Keep the outside transparent. Dimming and the talent frame apply to it as to the game's art. `examples/witch_s.png` and `examples/eva_s.png` are a matching pair in the game's style.

## witch_filter_on.png, eva_filter_on.png, witch_filter_label.png, eva_filter_label.png
Art for the Witch and Eva Angel buttons in the cat filter. Like the game's own trait buttons, each is a button with its label drawn over the middle of it:

- `witch_filter_on.png`, `eva_filter_on.png`: the colored button shown when the trait is selected, without text. The game's are 171 × 54.
- `witch_filter_label.png`, `eva_filter_label.png`: the trait's name, white with a black outline on a transparent background. The game's are 138 × 37.

A trait that is not selected shows its label on the game's gray button, as every other trait does. Each image is scaled to the game's size, so any size works; drawing at the game's size gives the sharpest result. Keep the outside of both images transparent. `examples/` holds a matching set of the four.

The cat game has no art of its own for these two buttons, so a trait appears in the filter only when a mod gives both of its images. Selecting it lists the cats that target that trait, talents included, like the other trait buttons.

## Target Witch and Target Eva Angel talents
The cat game knows these two talents but gives them to no cat, so it ships no art or text for them. The patch fills in what the game's own tables lack, so a cat given one shows its card's description and NP cost like any other Target talent. The talent then works in battle, lights the trait in the cat's trait rows with the talent frame, and counts in the cat filter.

### witch_talent.png, eva_talent.png
The talent's big icon on its card, in place of the game's own Witch or Eva Angel icon, the one enemies show. Scaled into the game's 64 × 64 box; the game's other Target icons are 51 × 51.

### Skill_name_042.png, Skill_name_043.png
The talent's name on its card: the game's own file names for these two talents, which it does not ship. 256 × 64, with the name in the 254 × 44 box at the top left, white with a black outline, like `Skill_name_041.png` and the others. Without one, the card shows no name. `examples/` holds an English pair.

The message after unlocking or upgrading names the talent "Target {name}", with the names below.

## traits.tsv
The names in the press-and-hold descriptions, which read "Effective against {name} enemies.", and in the talent messages. One line per trait. Columns are tab-separated. Lines starting with `#` and empty lines are skipped. An unreadable line is skipped, logged and, with the offline patch, listed in a message at the main menu.

`trait` `name`

- `trait`: `witch` or `eva`.
- `name`: up to 32 characters, without `<`, `>` or `|`.

Without a line, the names are `Witch` and `EVA Angel`, as in `examples/traits.tsv`:

```
# trait	name
witch	Witch
eva	EVA Angel
```

The game keeps these two descriptions as lines 14 and 15 of `nyankoPictureBook2_<language>.csv`, which it ships empty. A mod whose copy of that file already gives them text shows that text instead.
