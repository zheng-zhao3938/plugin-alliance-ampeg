<h1 align="center">Plugin Alliance Ampeg - Bass Amplifier Plugin Suite on Windows 10/11</h1>

<p align="center"><i>Plugin Alliance Ampeg is a collection of bass amplifier emulation plugins that recreates the sound of classic Ampeg rigs inside a digital audio workstation. It is built for bassists recording at home, studio engineers tracking bass sessions, and mixers who need a convincing bass tone without mic'ing a physical cabinet.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-ffa500?style=flat&labelColor=161b22" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Plugin Alliance Ampeg on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://zheng-zhao3938.github.io/plugin-alliance-ampeg/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Plugin Alliance Ampeg

Plugin Alliance Ampeg is a bass amplifier plugin suite from Plugin Alliance, modeled on the Ampeg SVT and B15 amplifier lines. Unlike generic amp simulators that approximate many styles at once, it focuses specifically on the Ampeg circuit and cabinet character, pairing amp models with cabinet impulse responses and dual-mic recording chains so the result sounds like a miked bass rig rather than a preset.

The suite was built for studio bass tracking and mix work on Windows, where it runs as a VST, VST3, or AAX plugin inside a DAW such as Ableton Live, Reaper, Cubase, or Pro Tools. It sits on a bass track or bus alongside your other plugins, handling amp tone, cabinet coloration, and mic blending in one place so you do not need separate amp, cab, and mic tools to get a usable bass sound.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Intel or AMD dual-core, SSE2 | Quad-core or better |
| RAM | 4 GB | 8 GB or more |
| Display | 1280x720 | 1920x1080 |
| Storage | 500 MB free | 1 GB free on an SSD |
| Host | VST3 or AAX compatible DAW | VST3 host with 64-bit support |

## What It Does

* Models the Ampeg SVT and B15 amplifier heads with their gain, EQ, and master controls.
* Loads cabinet impulse responses so the amp output carries the sound of a real speaker cabinet.
* Provides tone stack controls for shaping bass, midrange, and treble before and after the amp stage.
* Blends two microphone positions on the cabinet for a fuller recorded bass tone.
* Runs as a plugin inside a DAW, processing a live bass input or an existing recorded bass track.
* Saves and recalls full amp, cab, and mic setups as presets across sessions.

## Why It's Useful

If you record bass at home, you probably do not have a cranked SVT and a treated room to mic it in. This plugin gives you that sound on a track without waking the neighbors, and the cabinet impulse responses mean the tone has the weight and texture of a real speaker rather than a thin direct-input signal.

For engineers working on other people's sessions, a consistent bass tone that recalls exactly between takes saves a lot of time. You dial in the amp and mic blend once, save it as a preset, and every bass overdub in the project matches. That matters when the bassist comes back a week later or when you are matching a DI track to a reference mix.

It is also handy in the mix stage. If a recorded bass track sounds dull or lacks body, running it through the Ampeg models and adjusting the tone stack can rescue the part without re-amping through hardware or hunting for a sample to layer underneath.

## Getting Started

1. Download the installer from the Plugin Alliance product page and run it, choosing the VST3 format when prompted.
2. Open your DAW, rescan plugins, and add Plugin Alliance Ampeg to a bass track as an insert.
3. Pick the SVT or B15 amp model from the top of the plugin window to set the base character.
4. Choose a cabinet impulse response from the cab list so the amp is feeding a speaker model.
5. Set the input gain so the meter peaks around the middle of its range while you play, then adjust the tone stack to taste.
6. Play or replay the bass track and confirm the plugin is processing by watching the output meter move.

## Common Tasks

**Track a bass DI through the amp.** Insert Plugin Alliance Ampeg on the bass track, select the B15 model for a rounder tone, load a 1x15 cabinet impulse, and set the mic blend toward the darker mic. Arm the track and record as usual.

**Re-amp an existing DI track.** Drop the plugin onto the recorded bass track, pick the SVT model with a 8x10 cabinet, and raise the gain until the tone has bite. Adjust the midrange control to sit the bass in the mix.

**Match a reference bass tone.** Load a preset close to the target, then use the tone stack and mic blend to nudge the low end and presence until it sits alongside the reference. Save the result as a new preset for reuse.

**Print the bass to audio.** Set up the plugin on the bass track, dial in the tone, then freeze or bounce the track to a new audio file so the processing is baked in and the CPU is freed for other plugins.

## FAQ

### Can I use Plugin Alliance Ampeg without a physical bass amp?
Yes. The plugin replaces the amp and cabinet entirely, so you only need a bass, an audio interface, and a DAW to get an amplified bass tone on a track.

### Does it work with any DAW on Windows?
It runs in any host that supports VST3 or AAX plugins, which covers most current Windows DAWs including Reaper, Cubase, Studio One, and Pro Tools.

### Can I blend the two microphones independently?
Yes. The dual-mic section lets you set the level and position of each mic on the cabinet, so you can favor one or mix them for a fuller sound.

### Does the plugin add latency while recording?
The amp and cabinet processing adds a small amount of latency, so most users monitor through their interface's direct monitoring or enable the DAW's low-latency mode while tracking.

## Notes

Ampeg is a trademark of its respective owner. Plugin Alliance Ampeg is developed and distributed by Plugin Alliance, and this page is an independent description of the product for Windows users.