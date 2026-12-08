# Formats
Files that change how Witch and Eva Angel show in the trait rows. Each is optional.

## witch_s.png, eva_s.png
Art for the Witch and Eva Angel trait icons, drawn in place of the game's. A PNG of any size, scaled to fit the icon; the game's other trait icons are 41 × 41, the size to draw at for a sharp result. Keep the outside transparent. Dimming and the talent frame apply to it as to the game's art. `examples/witch_s.png` and `examples/eva_s.png` are a matching pair in the game's style.

## traits.tsv
The names in the press-and-hold descriptions, which read "Effective against {name} enemies." One line per trait. Columns are tab-separated. Lines starting with `#` and empty lines are skipped. An unreadable line is skipped, logged and, with the offline patch, listed in a message at the main menu.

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
