<h1 align="center">U He Satin 2 - Analog Tape Saturation Plugin on Windows 10/11</h1>

<p align="center"><i>U He Satin 2 is an analog-modeling saturation plugin for Windows that recreates the harmonic character of tape and tube drive stages. It is built for mixing and mastering engineers who want to add warmth, glue, and gentle color to their tracks without leaving the DAW.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-2b8a3e?style=flat" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="U He Satin 2 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://qingz960.github.io/u-he-satin-2/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About U He Satin 2

U He Satin 2 is a VST/AU plugin from U He that models analog saturation, pairing harmonic drive stages with tone shaping filters, a dry/wet mix control, output trim, and oversampling. Unlike simple waveshapers that only add distortion, Satin 2 models the full signal path of tape and tube circuits, so the character changes depending on how hard you push the input and where you set the filters. It runs as a plugin inside a DAW rather than as a standalone application, which means it slots into existing projects alongside your EQ, compressor, and reverb chains.

The plugin was designed for studio mixing and mastering sessions where subtle harmonic enhancement matters: vocal busses that need weight, drum busses that need cohesion, and full mixes that need the last few percent of analog feel. On Windows it loads in any VST3-compatible host, including Reaper, Ableton Live, Cubase, Studio One, and FL Studio. Because it processes audio in real time with low latency, it works both during tracking and during final mixdown, and its oversampling option lets you run it at higher internal rates when you are working on a mastering chain.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core Intel or AMD | Quad-core or higher |
| RAM | 4 GB | 8 GB or more |
| Plugin format | VST3-compatible host | VST3 host with sidechain support |
| Storage | 200 MB free | 500 MB free on SSD |
| Audio | 44.1 kHz audio interface | 96 kHz or higher interface for oversampling |

## What It Does

* Drives audio through modeled tape and tube saturation stages that add harmonic content as input level increases.
* Shapes the tonal balance with low-cut and high-cut filters placed before and after the drive stage.
* Blends the processed signal with the dry original using a continuous mix knob for parallel saturation.
* Trims the output level so gain staging stays consistent when you push the drive harder.
* Runs internal oversampling to reduce aliasing when saturation is applied at high drive settings.
* Saves and recalls presets so the same saturation character can be reused across projects and sessions.

## Why It's Useful

If you have ever mixed a song entirely in the box and felt that something was missing, saturation is often the answer. Digital recordings are clean to a fault, and adding a little harmonic weight to a vocal or a drum bus can make it sit in the mix without needing more EQ or compression. Satin 2 gives you that weight with enough control that you can dial in exactly how much color you want, from barely audible thickening to obvious tape-style compression.

The mix knob is the part that saves time in real sessions. Instead of setting up a parallel bus and routing a send, you can load one instance on the track and blend the saturated signal against the clean one. That makes it easy to try saturation on a full mix without committing, and easy to back off if it starts sounding too aggressive on a dense arrangement.

Oversampling matters more than it sounds. Saturation generates harmonics above the audible range, and without oversampling those harmonics fold back down as aliasing, which sounds like a gritty haze on top of the mix. Enabling oversampling in Satin 2 keeps the added harmonics clean, which is especially important on a mastering chain where every small artifact gets amplified.

## Getting Started

1. Download the U He Satin 2 installer from the U He website and run it, accepting the default VST3 install location.
2. Open your DAW and rescan plugins, then insert Satin 2 on a track or bus from the plugin browser.
3. Set the drive stage to Tape and leave the mix knob at 100 percent to hear the full effect before blending.
4. Play your source material and raise the input gain until you hear the character you want, then lower the output trim to match the bypassed level.
5. Enable oversampling in the plugin settings if you are working at 44.1 or 48 kHz, then save the setting as a preset for reuse.
6. Bypass and unbypass the plugin a few times to confirm the level-matched result sounds better, not just louder.

## Common Tasks

**Add warmth to a vocal track.** Insert Satin 2 on the vocal channel, choose the Tube drive stage, and raise the input until the voice thickens. Pull the mix knob back to around 30 percent so the effect stays subtle.

**Glue a drum bus together.** Load Satin 2 on the drum bus, set the drive stage to Tape, and push the input gently. Use the high-cut filter to tame harsh cymbals if the saturation brightens them too much.

**Saturate a full mix during mastering.** Place Satin 2 as the last insert on the master bus, enable oversampling, and keep the drive low. Match the output trim to the bypassed level and A/B the result before committing.

**Parallel-process a bass without a send.** Set the mix knob to 50 percent on the bass channel and drive the input harder than usual. The dry half keeps the low end solid while the wet half adds harmonic definition.

## FAQ

### Does Satin 2 work as a standalone application?

No, Satin 2 is a plugin only and requires a VST3-compatible host such as Reaper, Ableton Live, Cubase, or Studio One to run. It has no standalone window of its own.

### Can I use Satin 2 on more than one track in the same project?

Yes, you can insert as many instances as your CPU can handle. Each instance runs independently, so you can use different drive stages and settings on different tracks.

### What does the oversampling option actually change?

Oversampling runs the saturation math at a higher internal sample rate, which pushes aliasing artifacts above the audible range. It uses more CPU, so enable it on mastering chains and disable it on individual tracks if performance becomes an issue.

### Does Satin 2 add latency to my project?

Satin 2 reports its latency to the host, and most DAWs compensate automatically. If you hear timing issues, check that plugin delay compensation is enabled in your DAW settings.

## Notes

U He Satin 2 is a commercial plugin developed by U He. Windows, VST, and DAW names are trademarks of their respective owners. Feature availability and system behavior may vary by plugin version and host application.