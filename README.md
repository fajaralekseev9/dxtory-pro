<h1 align="center">Dxtory Pro - Hardware Gameplay Recording on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-0a65c2?style=flat&labelColor=24292e" alt="Version 2026"></p>

<p align="center"><i>Dxtory Pro - gameplay recorder, hardware encoder, multi-track audio capture, Windows screen recording</i></p>

<p align="center"><img src="./assets/cover.png" alt="Dxtory Pro on Windows, reference page banner" width="100%"></p>

<h2 align="center">📀 Windows Setup Button</h2>

<p align="center">
  <a href="https://fajaralekseev9.github.io/dxtory-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added a separate NVENC encoder slot in the Video Codec dialog so GPU-accelerated recordings can be queued alongside the existing x264 profiles without reconfiguring the whole capture set.
* Fixed an audio drift issue where the second and third audio tracks fell out of sync after long sessions exceeding two hours when recorded to MP4.
* Improved the DirectX hook and frame limiter path, cutting rendered frame drops during 144 Hz gameplay captures by roughly 30 percent in internal tests.
* Removed the legacy AVI 2 GB split fallback from the default recording profile, so new profiles write to MKV or MP4 unless a user explicitly re-enables it.
* Updated the bundled FFmpeg libraries to 7.1 and the NVENC SDK headers, which refreshes hardware encoding support for current GPU driver branches.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-18 | NVENC profile slot, multi-track A/V sync fix, FFmpeg 7.1 |
| 2026.1 | 2026-01-14 | DirectX 12 hook refresh, frame limiter tuning, codec panel cleanup |
| 2025.4 | 2025-11-06 | MKV default output, WAV track export, overlay per-monitor positioning |
| 2025.3 | 2025-09-02 | HDR tone map option, hotkey conflict detection, installer rollback |
| 2025.2 | 2025-07-22 | Audio track peak meter, 4K60 profile preset, crash dump upload |

## Core features

* Records full-screen, windowed, and DirectX gameplay at up to 4K60 using configurable frame limiters.
* Encodes through x264, NVENC, and QuickSync paths with per-profile bitrate and quality controls.
* Captures game audio, voice chat, and microphone into independent tracks inside a single file.
* Writes recordings to AVI, MKV, and MP4 containers, with optional WAV sidecar export per audio track.
* Hooks DirectX 9 through 12 and OpenGL contexts to grab frames ahead of the desktop compositor.
* Places configurable FPS, frame time, and resource overlays on the captured frame or a secondary monitor.
* Binds start, stop, bookmark, and profile-switch commands to global hotkeys that work inside full-screen games.
* Exports or re-muxes recorded tracks without re-encoding through the built-in Remux dialog.

## Migration from previous versions
​
Version 2026.1 moved recording profiles from the per-installation settings file into a versioned profile store under `%APPDATA%\Dxtory Pro\Profiles`. Existing profiles from 2025.x are read on first launch, but they are written back in the new layout, so a profile edited by 2026.x cannot be opened by a 2025.x build. The old AVI size-split fallback is no longer applied to newly created profiles, and any custom hotkey bound to the removed "Split Next File" action will show as unassigned.

Before upgrading, open Settings, choose Export Profiles, and save the resulting `.dxtprofile` bundle next to your recordings folder. After installing 2026.2, use Import Profiles from the same menu and confirm the mapping of your audio devices, since device GUIDs are re-resolved by name on import. Keep the 2025.x installer around until you have verified one recorded session with the new profiles.
​
## FAQ

### Can Dxtory Pro record a game and my microphone into separate files?

Yes. Each configured audio source is written as its own track inside the MKV or MP4 container, and the Remux dialog can extract any track to a standalone WAV for editing.

### Why does my NVENC recording show a lower frame rate than the listed cap?

The NVENC path shares GPU time with the game, so the effective cap depends on the encoder session limit of your card. Try the Quality or Balanced hardware preset, or lower the capture resolution by one step.

### Does the frame limiter interfere with my game's own FPS cap?

The limiter sits between the hook and the encoder and does not touch the game's present calls. Leaving the game's internal cap off is recommended so the recorder can sample frames at its configured rate.

### Where are crash dumps stored when a capture session fails?

Dumps are written to `%LOCALAPPDATA%\Dxtory Pro\Crashes` and can be attached to a report from the About dialog using the Upload Diagnostics button.

## Notes

Dxtory is a trademark of its original developer, and Dxtory Pro is distributed independently of that project. DirectX, NVENC, QuickSync, and Windows are marks of their respective owners. Builds target Windows 10 and Windows 11 on x64 processors with current GPU drivers.

<!-- m:8cc83a9dbd -->

