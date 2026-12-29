# BlueprintScreenSaver

A screen saver for Windows, written in Rust: an engineering terminal that drafts science fiction blueprints. A plotter
draws each sheet stroke by stroke, holds it, wipes it and starts the next, while a process log, signal traces and
gauges run beside it. The sheets are ships, circuit boards, floor plans, warp drives, shuttles, star charts, plant flow
diagrams and quantum circuits, and no two are the same. The terminal is on the main monitor, and the others go dark.
Everything on it is made up.

<p align="center">
  <a href="https://github.com/CodeGator/BlueprintScreenSaver/actions/workflows/check.yml?query=branch%3Amain"><img alt="Check status" src="https://img.shields.io/github/actions/workflow/status/CodeGator/BlueprintScreenSaver/check.yml?branch=main&style=flat-square&label=check&labelColor=16222c&logo=github&logoColor=white"></a>
  <a href="https://github.com/CodeGator/BlueprintScreenSaver/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/CodeGator/BlueprintScreenSaver?style=flat-square&label=release&labelColor=16222c&color=fad21e"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-fad21e?style=flat-square&labelColor=16222c"></a>
  <br>
  <img alt="Runs on Windows x64" src="https://img.shields.io/badge/runs%20on-Windows%20x64-fad21e?style=flat-square&labelColor=16222c">
  <img alt="Written in Rust" src="https://img.shields.io/badge/written%20in-Rust-fad21e?style=flat-square&labelColor=16222c&logo=rust&logoColor=white">
</p>

<p align="center">
  <a href="https://github.com/CodeGator/BlueprintScreenSaver/releases/latest"><img alt="Download BlueprintScreenSaver for Windows" height="40" src="https://img.shields.io/badge/Download%20for%20Windows-16222c?style=for-the-badge"></a>
</p>

![The general arrangement of a ship](docs/images/blueprint.png)

![A study of a warp drive](docs/images/warp-drive.png)

![A circuit board's schematic](docs/images/circuit.png)

## Install

Download the `.msi` from the
[latest release](https://github.com/CodeGator/BlueprintScreenSaver/releases/latest) and run it,
then choose **BlueprintScreenSaver** in Windows' screen saver settings. The
installer is not code-signed, so Windows may warn before running it.

## Build

```powershell
cargo build --release
Copy-Item target\release\BlueprintScreenSaver.exe target\release\BlueprintScreenSaver.scr
```

Copy `BlueprintScreenSaver.scr` somewhere permanent, then right click it and choose
**Install**. Windows runs the file from where it is.

To build the installer (`.msi`), run `tools\build-installer.ps1`. It needs the WiX Toolset v5.
The installer is not code-signed, so Windows may warn before running it.

## Switches

| Switch | Does |
| --- | --- |
| `/s` | Run full screen on every monitor |
| `/p <handle>` | Draw in the preview box |
| `/c` or none | Show the settings |

## Where things are

| Path | Holds |
| --- | --- |
| `src/drafting/mod.rs` | What a sheet is made of, and the title block |
| `src/drafting/*.rs` | One file for each kind of sheet |
| `src/terminal.rs` | Which sheet is up, how far the plotter has got and the log |
| `src/paint/` | Drawing the sheet, the panels and the lettering |
| `src/scene.rs`, `src/blit.wgsl` | Putting the drawing on the screen |
| `src/gpu.rs` | The graphics device |
| `src/saver.rs` | Windows, timer and input |
| `src/solo.rs` | Keeps CodeGator screen savers from running on top of one another |
| `src/host.rs` | Whether the computer is on its battery |
| `src/settings.rs` | The Settings dialog |
| `src/options.rs` | Settings stored in the registry |
| `src/about.rs` | The About window |
| `src/picture.rs` | Saves pictures of the sheets: `cargo test --release -- --ignored` |
| `assets/` | The About icon |

## Settings

| Setting | Does |
| --- | --- |
| Quality | Low, Medium or High. Choose a lower one if it stutters or the computer runs hot |
| Colors | Blueprint, Phosphor, Amber, Deep field, or a change with each sheet |
| Go Dark After | 15 minutes, 30 minutes, 1 hour, or never, to protect the display |
| Drawing Speed | From 1, a minute and a half a sheet, to 5, a quarter of a minute |
| Draw | Which kinds of sheet to show. With none ticked, all are drawn |
| Show the terminal panels | The log, signals and gauges beside the drawing. A tall screen never has them |
| Scan lines | The lines and dark corners of a tube |
| Dim and slow down on battery | Dimmer, and half as much work, while unplugged |

<img alt="The Settings window" src="docs/images/settings.png" width="304">

## Battery

With **Dim and slow down on battery**, the screen saver is dimmer, coarser and draws half as often
while the computer is unplugged.

## License

MIT; see [LICENSE](LICENSE).

Copyright (c) 2026 CodeGator
