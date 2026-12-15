<h1 align="center">Harrison Ava Mastering Eq - Mastering Equalizer Plugin on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-7e57c2?style=flat" alt="Version 2026"></p>

<p align="center"><i>Harrison Ava Mastering Eq - mastering equalizer, parametric EQ plugin, Mid/Side processing, precision filtering, tonal balance</i></p>

<p align="center"><img src="./assets/cover.png" alt="Harrison Ava Mastering Eq on Windows, reference page banner" width="100%"></p>

<h2 align="center">Install Guide for Windows 10/11</h2>

<p align="center">
  <a href="https://leafeastsync.github.io/harrison-ava-mastering-eq/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a linear-phase mode to the filter menu for all six parametric bands, selectable per band from the band settings panel.
* Fixed a gain offset bug in Mid/Side mode where the Side channel drifted by up to 0.2 dB after toggling band bypass.
* Improved offline render speed of the EQ engine by roughly 18 percent on 96 kHz sessions with high-pass and low-pass stages active.
* Added A/B snapshot recall with Ctrl+Shift+Z, restoring band gains, Q values, and Mid/Side balance from the last saved snapshot.
* Removed the legacy 32-bit VST2 wrapper, since only 64-bit hosts are supported.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.5 | 2026-02-18 | Linear-phase filter mode, Mid/Side drift fix, faster offline render |
| 2026.4 | 2026-01-07 | A/B snapshot recall, shelf slope control, mid-band Q preset |
| 2026.3 | 2025-11-22 | HiDPI scaling fix, preset browser search, sidechain routing |
| 2026.2 | 2025-10-09 | 6-band parametric layout, filter menu rework, CPU optimization |
| 2026.1 | 2025-08-27 | 64-bit VST3 and AAX builds, Mid/Side processing, spectrum zoom |

## Core features

* Six parametric EQ bands with selectable filter shapes: bell, shelf, high-pass, low-pass, and notch.
* Mid/Side processing with independent gain, frequency, and Q for the Mid and Side paths.
* Precision filtering with high-pass and low-pass stages up to 48 dB per octave.
* Resizable real-time spectrum analyzer with adjustable zoom and analyzer pre/post routing.
* A/B snapshot recall for comparing two EQ states without leaving the plugin window.
* Preset browser with search, folder organization, and import of third-party VST3 preset files.
* Support for VST3 and AAX 64-bit host formats on Windows 10 and 11.
​
## Migration from previous versions

Version 2026.x moved presets from the old per-user roaming folder to `Documents\Harrison Audio\Ava Mastering Eq\Presets`, and the 32-bit VST2 plugin has been removed entirely. Existing sessions that referenced the VST2 build will show the plugin as missing, so re-instantiate the VST3 version and reload the saved preset state. Band settings and Mid/Side values carry over unchanged, but linear-phase mode is a new per-band option that defaults to off for migrated presets.

To upgrade, run the 2026.5 installer, then use the "Import legacy presets" entry in the plugin's preset menu to copy any `.vstpreset` files from the previous roaming folder into the new location. Back up `%APPDATA%\Harrison Audio\Ava Mastering Eq` before uninstalling the old build, so no saved snapshots are lost during the transition.

## FAQ

### How does the linear-phase mode affect latency?

Linear-phase mode adds roughly 12 to 40 ms of latency depending on sample rate and filter slope, and host plugins report this to the DAW through standard latency compensation.

### Can I run Mid/Side and stereo processing in the same session?

Yes. Each plugin instance selects one routing mode, so insert two instances back to back if you need both stereo and Mid/Side stages on the same track.
​
### Do presets from third-party Harrison plugins load here?

Presets saved as `.vstpreset` files from other Harrison Audio plugins load through the preset browser, but band layouts that do not match the six-band structure are mapped to the closest available band count.

### Where are my A/B snapshots stored?

Snapshots are stored alongside the preset file in `Documents\Harrison Audio\Ava Mastering Eq\Presets` and are recalled automatically when the plugin is reloaded in the same host project.

## Notes

Harrison Audio and Ava Mastering Eq are trademarks of Harrison Audio LLC. Windows is a trademark of Microsoft Corporation. Plugin format names VST3 and AAX are property of their respective owners. Version numbers and release dates listed above reflect the current release train.

<!-- m:f34d953837 -->

