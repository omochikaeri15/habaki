# Habaki
Patches for a tower-defense cat game.

Each crate in this repository is a single patch, built into a native library for the game's `arm64` and `x86_64` builds. Patches are applied by [Hagane](https://github.com/omochikaeri15/hagane), which loads a patch in front of the game's own code without changing that code.

## Patches
- `hb-offline`: Play the game fully offline. Targets version `15.7.0` of the English release. Work in progress.

## Usage
Patches are not applied by hand. Put a patch's library files in a Hagane mod, then patch your APK through Hagane.

You must provide your own APK for Hagane to patch. APKs are not included in this repository; they must be obtained through your own personal and legal means. No game files or assets are included in this repository either.

Every patch only supports specific game versions and regions. Hagane checks your APK before anything is changed, and refuses a patch that does not support it.

## Legal
> These patches are not affiliated with, endorsed by, or sponsored by PONOS Corp. This project is for educational purposes only. Assets are copyright PONOS Corp. Please support the official release.
>
> These patches are intended to be used with legally obtained APKs only. Make sure to receive explicit permission from PONOS Corp. to use their data and assets.
>
> The developers of this project assume no responsibility for any legal issues, account bans, or damages resulting from the use of this software. Use at your own risk.
