# Crosshair T1 Privacy Policy

Version 2, effective December 13, 2026.

## Summary

**Crosshair T1 does not collect, store outside your PC or send any personal data.** It has no accounts, no telemetry, no usage statistics, no automatic crash reports and no ads. It does not connect to the internet unless you turn on automatic updates, and even then only to check for and download new versions from GitHub.

## What data the app handles

| Data | Where it stays | Why |
|---|---|---|
| Your settings (crosshairs, colors, profiles, hotkeys, language, background) and the version of the terms you accepted | `crosshair.ini` file, next to the `.exe`, on your PC | Remember your settings |
| Whether you turned on updates and when they were last checked | The same `crosshair.ini` | Check no more than once a day |
| The path of images you pick as crosshair or background | The same `crosshair.ini` | Load them again when the app starts |

None of this leaves your PC. To erase it all, exit the app and delete `crosshair.ini` (or uninstall it).

## Permissions the app uses on your PC

None of them needs administrator rights. The ones marked optional stay off until you turn them on.

| Permission | When | What exactly it does |
|---|---|---|
| Overlay window | Always | Draws the crosshair in a transparent, click-through window. It does not touch the game. |
| Global hotkeys | Always (you can change or remove them) | Registers only its own hotkeys with `RegisterHotKey` (`F8` by default). It does not see any other key. |
| One mouse button | Optional: only with *Hide when aiming* | Checks whether the button you picked for aiming (right, middle or side) is held to hide the crosshair. It logs, stores and sends nothing, and reads no other key and not the mouse position. |
| Start with Windows | Optional | Adds a `CrosshairT1` value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. Removed when you turn it off. |
| Clipboard | Only when you press *Copy* or *Paste* on a crosshair code | Reads or writes that code. It does not look at the clipboard at any other time. |
| Image files | Only when you pick an image | Opens the image you choose to use it as crosshair or background. |
| Internet | Optional: only with *Automatic updates* (the app asks the first time; change it in Settings > General) | Once a day it asks `api.github.com` for the latest published version of this repository. If there is a newer one, it downloads `CrosshairT1.exe` and `SHA256SUMS.txt` from the official GitHub Releases, verifies the SHA-256 checksum and replaces the `.exe` for the next start. It sends none of your data or the app's; as with any connection, GitHub sees your IP address, governed by the [GitHub privacy statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement). The Steam version does not use this: Steam updates it. |

The technical detail, verifiable in the source code, is in [TRANSPARENCIA.md](../TRANSPARENCIA.md).

## Steam

If you use the Steam version, Steam (Valve) may record data such as play time, as with any program in its store. Steam does that, not Crosshair T1, and it is governed by [Valve's privacy policy](https://store.steampowered.com/privacy_agreement/). Crosshair T1 does not use the Steam API to collect data.

## Children

Since the app collects no data from anyone, it collects no data from children.

## Your rights

Data protection laws (such as the GDPR in the European Union, the CCPA in California, or the laws of Mexico, Argentina, Colombia, Chile and other countries) give you the right to access, correct and erase your data. Because all of the app's data is only on your PC, you can do that yourself by opening or deleting `crosshair.ini`. The authors hold no data of yours to hand over or delete.

## Changes

If a future version changed anything in this policy, the version number will go up, the change will be explained and the app will ask you to accept it before turning it on. Version 2 added optional automatic updates.

## Contact

https://github.com/stopt1mon-design/CrossHairT1/issues
