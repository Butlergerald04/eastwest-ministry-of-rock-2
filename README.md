<h1 align="center">Eastwest Ministry Of Rock 2 - Multitrack Rock Instrument Library for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-2563eb?style=flat&labelColor=24292e" alt="Release v1.0"></p>

<p align="center"><i>Eastwest Ministry Of Rock 2 - rock guitar library, bass and drum kits, film scoring sessions, multitrack riff builder</i></p>

<p align="center"><img src="./assets/cover.png" alt="Eastwest Ministry Of Rock 2 on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 Install Wizard for Windows</h2>

<p align="center">
  <a href="https://butlergerald04.github.io/eastwest-ministry-of-rock-2/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added 14 new double-tracked rhythm guitar patches to the Riff Builder browser, grouped under Modern Metal and Classic Rock banks.
* Fixed a MIDI channel bleed bug where strum keys on channel 2 triggered notes on the Bass DI instrument loaded in the same PLAY session.
* Improved disk streaming for the drum kit mics, cutting initial load time for the full Kit A preset by roughly 40 percent.
* Removed the legacy 32-bit VST2 wrapper; the library now loads exclusively through the 64-bit VST3 and standalone PLAY hosts.
* Updated the sample decryption component to build 7.2, resolving failed authorization prompts on Windows 11 24H2 after sleep.

## Recent releases
​
| Version | Date | Highlights |
| --- | --- | --- |
| 2026.4.1 | 2026-09-18 | Riff Builder banks, 64-bit VST3 only, faster drum streaming |
| 2026.4.0 | 2026-08-27 | New double-tracked guitars, Bass DI fixes, decryption update |
| 2026.3.2 | 2026-06-11 | Kit B mic mix presets, choke group fixes, Win11 sleep fix |
| 2026.3.0 | 2026-04-30 | Rebuilt browser search, per-articulation velocity curves |
| 2026.2.1 | 2026-03-05 | Hotfix for authorization prompts, installer cleanup |

## Core features

* Multitrack rock guitar library with double-tracked rhythm, lead, and harmonic articulations mapped to separate MIDI channels.
* Strum engine with up and down stroke keys, palm mute, and fret noise samples that respond to modulation wheel input.
* Bass instruments covering picked, fingered, and DI tone options with a performance script for alternate picking patterns.
* Full drum kits recorded with close mics, overheads, room, and ambient layers on individually adjustable outputs.
* Built-in Riff Builder browser for auditioning and importing MIDI phrases into a session at the host tempo.
* Support for VST3, AU, and AAX plug-in formats alongside a standalone keyboard and MIDI input host.
* Per-instrument memory and disk streaming controls in the PLAY System Preferences panel.
* Content organized into instrument banks that can be loaded, purged, or swapped without restarting the host.

## Migration from previous versions

Projects saved with the 2025 line will reopen with all instrument banks intact, but the legacy 32-bit VST2 wrapper is gone, so older sessions that reference it must be repointed to the VST3 plug-in. The Riff Builder library moved from the application data folder to a per-user content path, and custom browser tags saved under the old location are not read automatically. Drum kit presets from 2025 render with the same samples, though the default room mic balance shifted slightly in Kit A.

Before upgrading, back up the C:\ProgramData\Eastwest\MinistryOfRock2 folder, which holds the current Riff Builder library and preset index. Run the 2026.4.1 installer from an elevated command prompt and let it scan existing content, then use the Import Legacy Settings option in the PLAY Settings menu to pull browser tags and kit mixes forward into the new per-user location. Reopen each project and confirm the VST3 instance loads before deleting the backup.

## FAQ

### Can I load the guitar and bass instruments in the same PLAY instance?

Yes. Each instrument occupies its own slot, and MIDI channels are assigned per slot in the PLAY browser. The 2026.4.1 release fixes a bug where channel 2 could bleed between the strum engine and the Bass DI instrument.

### Does the Riff Builder output standard MIDI that I can edit in my DAW?

Riff Builder phrases are written to a MIDI item you can drag into the host timeline. Once on the track they behave like any other MIDI clip, so notes, velocities, and sustain lengths can be edited freely.
​
### Can I route the drum kit close mics to separate outputs?

Yes. Open the drum instrument's Output assignment panel in PLAY and switch from the stereo default to individual channels for kick, snare, toms, overheads, and room. Each channel then appears as a separate output in the host.

### What happens to my browser tags after the update?

Tags stored in the old application data location are not migrated automatically. Run Import Legacy Settings from the PLAY Settings menu after installing 2026.4.1, or re-enter tags manually in the rebuilt search panel.

## Notes

Eastwest, Ministry Of Rock, and PLAY are trademarks of EastWest Sounds, Inc. Windows is a trademark of Microsoft Corporation. This page documents software behavior as released by the vendor for Windows 10 and Windows 11 systems.

<!-- m:bc24b8753e -->

