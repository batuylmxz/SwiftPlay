<div align="center">

# ▶ SwiftPlay
<img width="2688" height="1512" alt="swiftplay" src="https://github.com/user-attachments/assets/0ebc3c2f-9213-4456-ae3f-9c212112580c" />

**Lightweight. Instant. Hardware Accelerated.**

A minimalist, OLED-black video player for Windows 11, built with pure Rust and libmpv.
No Electron. No WebView. No clutter.

![Platform](https://img.shields.io/badge/Windows-11-000000?style=flat-square)
![Rust](https://img.shields.io/badge/Rust-native-FF6600?style=flat-square)
![License](https://img.shields.io/badge/License-GPL--3.0-000000?style=flat-square)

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

Fork the repository and run the **build** workflow from the **Actions** tab. It produces both the installer and the portable package. No local tools required.

## Built with

[Rust](https://www.rust-lang.org) · [egui](https://github.com/emilk/egui) · [mpv](https://mpv.io) · [FFmpeg](https://ffmpeg.org) · [Inno Setup](https://jrsoftware.org/isinfo.php)

## License

Released under **GPL-3.0**. Bundled libmpv builds come from [shinchiro/mpv-winbuild-cmake](https://github.com/shinchiro/mpv-winbuild-cmake).
