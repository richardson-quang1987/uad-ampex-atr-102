<h1 align="center">Uad Ampex Atr 102 - Tape Emulation Plugin on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-0a65c2?style=flat&labelColor=555" alt="Release 2026"></p>

<p align="center"><i>Uad Ampex Atr 102 - tape saturation, wow and flutter, repro EQ, mastering plugin</i></p>

<p align="center"><img src="./assets/cover.png" alt="Uad Ampex Atr 102 on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 Quick Setup for Windows</h2>

<p align="center">
  <a href="https://richardson-quang1987.github.io/uad-ampex-atr-102/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Uad Ampex Atr 102

Uad Ampex Atr 102 is a tape machine emulation plugin from Universal Audio that recreates the Ampex ATR-102 two-track recorder. It models tape saturation, wow and flutter, and repro head EQ curves for mix playback and mastering work inside a DAW on Windows.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Intel Core i5 or AMD equivalent | Intel Core i7 or AMD Ryzen 7 |
| RAM | 8 GB | 16 GB |
| GPU | Not required | Not required |
| Storage | 500 MB free space | 1 GB free space |
| Host | VST3 or AAX capable DAW | UAD-2 or UADx compatible host |

## Recipes

### Recipe 1: Print a mix through the tape machine

Bounce a stereo mix with tape coloration baked in.
​
1. Insert Uad Ampex Atr 102 on the master bus and open the plugin window.
2. Set Tape Speed to 15 IPS and choose the 900 tape formula from the Tape Type selector.
3. Push Input gain until the VU meters read around +3 on peaks, then trim Output to match bypass level.
4. Enable Wow and Flutter at a low setting, then export the mix through the plugin with the DAW bounce dialog.

**Gotcha:** Level-matched A/B against bypass is the only way to judge saturation honestly, since louder always sounds better at first listen.

### Recipe 2: Add repro EQ curve for mastering

Use a repro head curve to shape the top end on a master.
​
1. Load Uad Ampex Atr 102 on the master chain after your compressor.
2. Open the Repro EQ section and select the NAB curve.
3. Sweep the high shelf trim to taste, watching the response display for the treble lift.
4. Compare against a flat bypass, then commit the setting before rendering.

**Gotcha:** Repro EQ stacks with tape saturation, so dial the curve first and add drive after, not the other way around.

### Recipe 3: Dial subtle wow and flutter on a bus

Introduce pitch drift on a submix without wrecking timing.

1. Insert the plugin on a drum or synth bus rather than the master.
2. Set Wow and Flutter to a low depth and slow rate.
3. Solo the bus and listen for pitch drift against the dry reference.
4. Reduce depth further if transients smear, then unsolo and check in context.

**Gotcha:** High flutter depth on percussive material creates audible smearing that survives the mix and cannot be removed later.

### Recipe 4: Save and recall a tape preset

Store a consistent tape sound across sessions.

1. Configure tape speed, formula, EQ curve, and drive to your preferred values.
2. Open the preset menu in the plugin header and choose Save As.
3. Name the preset and store it in the user preset folder.
4. Reload the preset in a new project to confirm the settings persist.
​
**Gotcha:** Presets store drive settings but not input trim on the host side, so trim mismatches between sessions can change the saturation amount.
​
### Recipe 5: Set up latency compensation in the DAW

Keep the track aligned after inserting the plugin.

1. Insert Uad Ampex Atr 102 on a track that carries timing-critical material.
2. Open the DAW audio settings and confirm plugin delay compensation is enabled.
3. Check the reported latency value in the plugin info panel.
4. Nudge the region if your DAW does not auto-compensate.

**Gotcha:** Some hosts report the wrong latency for emulation plugins, so verify by nulling a click track against a dry copy.

### Recipe 6: A/B tape speed on a full song

Compare 15 IPS and 30 IPS across the whole mix.

1. Insert the plugin on the master and set Tape Speed to 15 IPS.
2. Render a full bounce and label the file.
3. Switch Tape Speed to 30 IPS, re-render, and label the second file.
4. Import both into a comparison project and switch between them at matched loudness.

**Gotcha:** 30 IPS changes both the EQ curve and the head bump, so adjusting only speed without rechecking repro EQ will skew the comparison.

## FAQ

### Does Uad Ampex Atr 102 require UAD hardware?

The UAD-2 version runs on Apollo or UAD-2 hardware, while the UADx native version runs on CPU without DSP hardware.

### Can I run the plugin in any DAW on Windows?

It runs as VST3 or AAX inside a compatible host, so check that your DAW supports those formats before purchase.

### Does the plugin add latency on a track?

The emulation introduces a small processing delay that host delay compensation normally absorbs automatically.

### Can I use it on a single track instead of the master?

Yes, it works on individual tracks and buses, and per-track use is common for drums, guitars, and vocals.

## Notes

Uad Ampex Atr 102 is a product of Universal Audio. Ampex and ATR-102 are trademarks of their respective owners. This page documents typical workflows only and is not affiliated with or endorsed by Universal Audio.

<!-- m:80edd1047c -->
