# Offline
Makes the cat game fully offline, for good. Nothing reaches the game's servers, and nothing in the game ever asks for an update to keep working.

Banners, events, missions, bonuses and login rewards run on a schedule the patch generates on the device. The Officers' Club is switched on and off with the button that normally offers to buy it, ad rewards come without the ad, and the language can be changed any time. No web page or network dialog ever opens. The downloaded data is read straight out of the bundled store, so nothing is unpacked a second time. A mod can replace the schedule and turn the club off with its own files; see `assets/FORMATS.md`.

## Targets
| Version | Region | Architectures |
|---|---|---|
| 15.7.0 | EN | `arm64`, `x86_64` |

Required: it is never installed on any other build, and 32-bit devices are not supported.
