# Triptych
Gives each of the cat game's three Empire of Cats chapters its own stages. The game normally plays the same 48 stages in all three chapters, only harder each time; with this patch a mod can give every chapter its own stage files, with their own enemy magnifications as in Into the Future, and set each chapter's deploy cost, enemy strength, energy and cannon recharge with an `eoc.tsv`. A chapter without its own files keeps the shared ones. File names and formats are in `assets/FORMATS.md`.

For now it also starts a new save with chapters 1 to 3 cleared and every treasure superior, to make testing quicker. That part is temporary and will be removed; existing saves are never touched.

Pack it together with other patches, e.g. `cargo pack offline triptych`.

## Targets
| Version | Region | Architectures |
|---|---|---|
| 15.7.0 | EN | `arm64`, `armv7`, `x86_64`, `x86` |

Not required: on any other build it is skipped with a message, and the game keeps its shared stages.
