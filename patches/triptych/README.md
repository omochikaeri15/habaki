# Triptych
Gives each Empire of Cats chapter its own stages and rules.

- A chapter reads its own stage files first and the shared ones when it has none.
- Its own files set enemy strength with their magnification column, and the enemy base's health as written.
- `eoc.tsv` sets each chapter's deploy cost, enemy strength, enemy base health, energy, and cannon recharge.

File names and formats: `assets/FORMATS.md`.

## Targets
| Version | Region | Architectures |
|---|---|---|
| 15.7.0 | EN | `arm64`, `armv7`, `x86_64`, `x86` |

On any other game version, the game runs without it and shows a message saying so.
