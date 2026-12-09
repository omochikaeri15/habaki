# Offline
Makes the cat game fully offline. Nothing reaches the game's servers, and the game never asks for an update.

- Banners, events, missions, bonuses and login rewards run on a schedule generated on the device.
- Ad rewards are given without the ad, and no banner ads show.
- One free Cat Ticket every day.
- Officers' Club: Buy Gold Pass gives 30 days; Renew, in the last 3 days, adds 30 more.
- No web page or network dialog opens.
- A Restart Pack bought in the item shop or claimed from the mailbox asks to be used right there, not at the next visit to the main menu; using it returns to the main menu, as it does there.
- Challenge Battle always lists last among the event stages.
- An item shop item priced 0 is free; the game otherwise takes 500 Cat Food for it.
- The main menu's Event Calendar opens as a page built on the device, filled by the game with the running schedule.
- Google Play services is cut off too: analytics and push registration are switched off as the game starts, the advertising ID is withheld, and the account's store purchases are never read.
- English only: the game starts in English without asking, and Change Language does nothing.
- A loaded save's inquiry code is replaced with `offline` and its account token is cleared, so real codes are never shown or kept.
- Downloaded data is read from the bundled store; nothing is unpacked a second time.
- Mod files can replace the schedule, fill the mailbox, show news at the main menu, and turn the club, ad rewards and the daily ticket off: `mods/README.md`.

## Targets
| Version | Region | Architectures |
|---|---|---|
| 15.7.0 | EN | `arm64`, `armv7`, `x86_64`, `x86` |

On any other game version, the game shows a message and closes.
