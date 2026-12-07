# Formats
A mod file that turns the built-in save page off. It is optional; without it, the page is on.

Columns are tab-separated. Lines starting with `#` and empty lines are skipped. A line that cannot be read is skipped, logged and, with the offline patch, listed in a message at the main menu.

## transfer.tsv
On and off switches. A switch that isn't listed, or the whole file missing, is `on`.

`switch` `on` or `off`

- `page`: the built-in save page. `on`: the data transfer button opens it, with Export to…, Import from… and Restore backup. `off`: the button opens the game's own data transfer page.

## Example
`transfer.tsv` beside this file.
