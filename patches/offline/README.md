# Offline
Makes the cat game fully offline, for good. Nothing reaches the game's servers, and nothing in the game ever asks for an update to keep working.

Banners, events, missions, bonuses and login rewards run on a schedule the patch generates on the device. The Officers' Club starts off and is switched on and off with the Buy Gold Pass button, ad rewards come without the ad, and a free Cat Ticket comes every day. No web page or network dialog ever opens. The downloaded data is read straight out of the bundled store, so nothing is unpacked a second time. A mod can replace the schedule, fill the mailbox and turn the club, ad rewards and the daily ticket off with its own files; see `assets/FORMATS.md`.

## Targets
| Version | Region | Architectures |
|---|---|---|
| 15.7.0 | EN | `arm64`, `armv7`, `x86_64`, `x86` |

Required: it is never installed on any other build. If it ends up on one anyway, the game shows a message and closes.
