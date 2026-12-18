# Crosshair T1 Privacy Policy

Version 3, effective December 18, 2026. Change from version 2: adds the Microsoft Store version (where it stores settings, how it starts with Windows and that it does not use automatic updates). What the app collects does not change.

## Summary

**Crosshair T1 does not collect, store outside your PC or send any personal data.** It has no accounts, no telemetry, no usage statistics, no automatic crash reports and no ads. It does not connect to the internet unless you turn on automatic updates, and even then only to check for and download new versions from GitHub.

**It also does not capture or record the screen, does not read the memory or files of any game, does not inject code into other programs, installs no drivers and does not simulate the keyboard or mouse.** It only draws the crosshair in its own transparent window.

## What data the app handles

| Data | Where it stays | Why |
|---|---|---|
| Your settings (crosshairs, colors, profiles, hotkeys, language, background) and the version of the terms you accepted | `crosshair.ini` file, on your PC: next to the `.exe`, or in the app's private folder (`%LOCALAPPDATA%\CrosshairT1`, kept separately by Windows) if you installed it from Microsoft Store | Remember your settings |
| Whether you turned on updates and when they were last checked | The same `crosshair.ini` | Check no more than once a day |
| The path of images you pick as crosshair or background | The same `crosshair.ini` | Load them again when the app starts |

None of this leaves your PC. To erase it all, exit the app and delete `crosshair.ini`, or uninstall it (for the Microsoft Store version, uninstalling also makes Windows delete its private folder).

## Permissions the app uses on your PC

None of them needs administrator rights. The ones marked optional stay off until you turn them on.

| Permission | When | What exactly it does |
|---|---|---|
| Overlay window | Always | Draws the crosshair in a transparent, click-through window. It does not touch the game. |
| Global hotkeys | Always (you can change or remove them) | Registers only its own hotkeys with `RegisterHotKey` (`F8` by default). It does not see any other key. |
| One mouse button | Optional: only with *Hide when aiming* | Checks whether the button you choose (right, middle or side) is held to hide the crosshair. It logs, stores and sends nothing, and reads no other key and not the mouse position. |
| Start with Windows | Optional | Adds a `CrosshairT1` value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. Removed when you turn it off. In the Microsoft Store version it is a Windows startup task, off by default, that you turn on or off in *Settings > Apps > Startup*. |
| Clipboard | Only when you press *Copy* or *Paste* on a crosshair code | Reads or writes that code. It does not look at the clipboard at any other time. |
| Image files | Only when you pick an image | Opens the image you choose to use it as crosshair or background. |
| Internet | Optional: only with *Automatic updates* (the app asks the first time; change it in Settings > General) | Once a day it asks `api.github.com` for the latest published version of this repository. If there is a newer one, it downloads `CrosshairT1.exe` and `SHA256SUMS.txt` from the official GitHub Releases, verifies the SHA-256 checksum and replaces the `.exe` for the next start. It sends none of your data or the app's; as with any connection, GitHub sees your IP address, governed by the [GitHub privacy statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement). The Steam and Microsoft Store versions do not use this: their store updates them. |

The technical detail, verifiable in the source code, is in [TRANSPARENCIA.md](../TRANSPARENCIA.md).

## Steam

If you use the Steam version, Steam (Valve) may record data such as play time, as with any program in its store. Steam does that, not Crosshair T1, and it is governed by [Valve's privacy policy](https://store.steampowered.com/privacy_agreement/). Crosshair T1 does not use the Steam API to collect data.

## Microsoft Store

If you install the app from Microsoft Store, Microsoft may record data about the download, installation, updates and Windows error reports, as with any app in its store, and may share aggregated, anonymous statistics (such as the number of downloads) with the developer. Microsoft does that, not Crosshair T1, and it is governed by the [Microsoft Privacy Statement](https://privacy.microsoft.com/privacystatement). In the Store version automatic updates do not exist (Microsoft Store updates it), so the app never connects to the internet.

## Children

Since the app collects no data from anyone, it collects no data from children.

## Your rights

Data protection laws (such as the GDPR in the European Union, the CCPA in California, or the laws of Mexico, Argentina, Colombia, Chile and other countries) give you the right to access, correct and erase your data. Because all of the app's data is only on your PC, you can do that yourself by opening or deleting `crosshair.ini`. The authors hold no data of yours to hand over or delete.

## Changes

If a future version changed anything in this policy, the version number will go up, the change will be explained and the app will ask you to accept it before turning it on. Version 2 added optional automatic updates.

## Contact

https://github.com/stopt1mon-design/CrossHairT1/issues
