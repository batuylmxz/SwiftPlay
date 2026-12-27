<div align="center">

# ▶ SwiftPlay
<img width="2688" height="1512" alt="swiftplaybanner" src="https://github.com/user-attachments/assets/9cd8b369-8cc0-4d1a-a0ae-63add621bf45" />

**Lightweight. Instant. Hardware Accelerated.**

A minimalist, OLED-black video player for Windows 11, built with pure Rust and libmpv.
No Electron. No WebView. No clutter.

[![Windows](https://img.shields.io/badge/Windows_11-FF6600?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/batuylmxz/SwiftPlay/releases)
[![Rust](https://img.shields.io/badge/Rust-FF6600?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![libmpv](https://img.shields.io/badge/libmpv-FF6600?style=for-the-badge&logo=mpv&logoColor=white)](https://mpv.io)
[![License](https://img.shields.io/badge/License-GPL_3.0-FF6600?style=for-the-badge)](https://github.com/batuylmxz/SwiftPlay/blob/HEAD/LICENSE)
[![Build](https://img.shields.io/github/actions/workflow/status/batuylmxz/SwiftPlay/build.yml?style=for-the-badge&label=Build)](https://github.com/batuylmxz/SwiftPlay/actions)
[![Downloads](https://img.shields.io/github/downloads/batuylmxz/SwiftPlay/total?style=for-the-badge&color=FF6600&label=Downloads)](https://github.com/batuylmxz/SwiftPlay/releases)

### [⬇ Download the latest release](../../releases)

</div>

---

## Why SwiftPlay?

Most video players are packed with menus you never open. SwiftPlay keeps the video in front: edge-to-edge controls that fade away when you stop moving, and a pure black canvas that looks right at home on OLED displays.

## Features

- ⚡ **Fast startup**: the window appears while the video engine loads in the background
- 🎞 **Plays what you have**: MP4, MKV, WebM, MOV, AVI, FLV, WMV, M4V, with H.264, HEVC, VP9 and AV1
- 🚀 **Hardware accelerated** decoding where your GPU supports it
- ✂️ **Lossless trim**: pick a start and end, then save without re-encoding
- 📂 **Folder playlist**: jump to the previous or next video in the same folder
- 🪟 **Single window**: opening another video reuses the running player
- 📌 **Always on top** for watching while you work
- 🔁 **One-click replay** when a video ends

## Install

| Package | Best for |
| --- | --- |
| **SwiftPlay-Setup.exe** | Most users. Adds SwiftPlay to *Open with* and *Default apps*. No admin rights needed. |
| **Portable ZIP** | Unzip and run. Keep all files in the same folder. |

> Windows SmartScreen may warn you because the app is not code-signed. Choose **More info → Run anyway** if you trust the download.

Trimming requires FFmpeg:

```
winget install Gyan.FFmpeg
```

Lossless trimming cuts on keyframes, so the start point may shift by a few seconds.

## Shortcuts

| Key | Action |
| --- | --- |
| `Space` | Play, pause, replay |
| `←` `→` | Seek 5 seconds |
| `↑` `↓` / mouse wheel | Volume |
| `M` | Mute |
| `F` / double-click | Fullscreen |
| `Esc` | Exit fullscreen |
| `N` / `Page Down` | Next video |
| `P` / `Page Up` | Previous video |
| `T` | Always on top |

## Build it yourself
Download the setup file from the Releases tab. 

## Built with

[Rust](https://www.rust-lang.org) · [egui](https://github.com/emilk/egui) · [mpv](https://mpv.io) · [FFmpeg](https://ffmpeg.org) · [Inno Setup](https://jrsoftware.org/isinfo.php)

## License

Released under **GPL-3.0**. Bundled libmpv builds come from [shinchiro/mpv-winbuild-cmake](https://github.com/shinchiro/mpv-winbuild-cmake).
