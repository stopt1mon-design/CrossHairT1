# Crosshair T1 Privacy Policy

Version 2, effective December 18, 2026. Change from version 1: adds the Microsoft Store version (where it stores settings and how it starts with Windows). What the app collects does not change: nothing.

## Summary

**Crosshair T1 does not collect, store outside your PC or send any personal data.** It has no accounts, no telemetry, no usage statistics, no automatic crash reports and no ads, and it does not connect to the internet.

**It also does not capture or record the screen, does not read the memory or files of any game, does not inject code into other programs, installs no drivers and does not simulate the keyboard or mouse.** It only draws the crosshair in its own transparent window.

## What data the app handles

| Data | Where it stays | Why |
|---|---|---|
| Your settings (crosshairs, colors, profiles, hotkeys, language, background) and the version of the terms you accepted | `crosshair.ini` file, on your PC: next to the `.exe`, or in the app's private folder (`%LOCALAPPDATA%\CrosshairT1`, kept separately by Windows) if you installed it from Microsoft Store | Remember your settings |
| The path of images you pick as crosshair or background | The same `crosshair.ini` | Load them again when the app starts |

None of this leaves your PC. To erase it all, exit the app and delete `crosshair.ini`, or uninstall it (for the Microsoft Store version, uninstalling also makes Windows delete its private folder).

## Permissions the app uses on your PC

None of them needs administrator rights. The ones marked optional stay off until you turn them on.

| Permission | When | What exactly it does |
|---|---|---|
| Overlay window | Always | Draws the crosshair in a transparent, click-through window. It does not touch the game. |
| Global hotkeys | Always (you can change or remove them) | Registers only its own hotkeys with `RegisterHotKey` (`F8` by default). It does not see any other key. |
| Aim mouse button | Optional: only with *Hide when aiming* | Checks whether the button you choose (right, middle or side) is held to hide the crosshair. It logs, stores and sends nothing, and reads no other key and not the mouse position. |
| Start with Windows | Optional | Adds a `CrosshairT1` value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. Removed when you turn it off. In the Microsoft Store version it is a Windows startup task, off by default, that you turn on or off in *Settings > Apps > Startup*. |
| Clipboard | Only when you press *Copy* or *Paste* on a crosshair code | Reads or writes that code. It does not look at the clipboard at any other time. |
| Image files | Only when you pick an image | Opens the image you choose to use it as crosshair or background. |

The technical detail, verifiable in the source code, is in [TRANSPARENCIA.md](../TRANSPARENCIA.md).

## Steam

If you use the Steam version, Steam (Valve) may record data such as play time, as with any program in its store. Steam does that, not Crosshair T1, and it is governed by [Valve's privacy policy](https://store.steampowered.com/privacy_agreement/). Crosshair T1 does not use the Steam API to collect data.

## Microsoft Store

If you install the app from Microsoft Store, Microsoft may record data about the download, installation, updates and Windows error reports, as with any app in its store, and may share aggregated, anonymous statistics (such as the number of downloads) with the developer. Microsoft does that, not Crosshair T1, and it is governed by the [Microsoft Privacy Statement](https://privacy.microsoft.com/privacystatement). The Store version is the same program: it has no internet access permission and no other permission beyond what it needs to run as a desktop app.

## Children

Since the app collects no data from anyone, it collects no data from children.

## Your rights

Data protection laws (such as the GDPR in the European Union, the CCPA in California, or the laws of Mexico, Argentina, Colombia, Chile and other countries) give you the right to access, correct and erase your data. Because all of the app's data is only on your PC, you can do that yourself by opening or deleting `crosshair.ini`. The authors hold no data of yours to hand over or delete.

## Changes

If a future version changed anything in this policy (for example, by adding an optional feature that uses the internet), the version number will go up, the change will be explained, and the app will ask you to accept it before turning it on.

## Contact

https://github.com/stopt1mon-design/CrossHairT1/issues
