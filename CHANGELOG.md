# LMB-Minc changelog

[User guide](README.md) · [简体中文使用指南](README.zh-CN.md) · [Build instructions](BUILD.md)

## [1.1.0](https://github.com/X-Minc/LMB-Minc/releases/tag/v1.1.0)

### Changes since 1.0.0

- **Language** — The launcher and F10 menu now share one language setting. Choose English, Simplified Chinese or the system default in **Overlay & HUD → Language**. Launcher search accepts Chinese names and English keywords.
- **Graphics presets** — Save, overwrite, rename and delete custom presets in the launcher. Presets now include lighting, SDR/HDR exposure and memory settings. F10 shares the preset files and lists the first four valid custom presets in filename order.
- **Lighting and Beer RR** — Adjust thin-line suppression, highlight compression and separate SDR/HDR exposure offsets in **Tools → Lighting**. Restore the five settings backed up when you enabled Beer RR in the launcher.
- **DLSS 5** — Choose Original, Natural or Enhanced to set strength, structure, tone and skin together. Enable DLSS 5 separately.
- **GPU scheduling** — The engine filters waits by resource, reuses command list storage within a batch and selects the best-fitting upload space. Queue polling adapts between 25 and 250 microseconds.
- **Diagnostics** — The launcher shows the latest complete sample of frame rate, VRAM usage, budget and shared memory. Logs report `low1_fps` from the average duration of the slowest 1% of frames in the sample.

### Upgrading from 1.0.0

Close the game and launcher. Back up saves, mods, `lmb.toml` and any `presets` folder. Extract the complete ZIP into a new directory and run `start-portable.cmd`. Verify your settings, saves and mods before removing the previous installation.

## [1.0.0](https://github.com/X-Minc/LMB-Minc/releases/tag/v1.0.0)

### Changes from LarpMoreBetter 0.8.1

The first stable release uses [LarpMoreBetter 0.8.1](https://github.com/larp-more-better/larp-more-better/releases/tag/v0.8.1) as its baseline.

- **Asset streaming** — The graphics queue waits for the relevant copy operations when their dependencies are known. Otherwise, it waits for all copies. The fast polling path waits up to 250 microseconds before sleeping.
- **VRAM management** — Enabled WDDM residency priorities on supported GPUs. After DLSS quality changes, the engine rechecks memory pressure during up to three cleanup cycles and reclaims idle resources.
- **DLSS** — Added the openNR path and automatic selection of FP8 for RTX 50 and community FP16 for RTX 20, 30 and 40. Set `LARP_DLSS_SR_REUSE=1` to reuse compatible standard Super Resolution instances across contexts.
- **Rendering** — Updated descriptor waits, temporary texture metadata caching, pipeline compilation queue scans and frame timing.
- **Diagnostics** — Added performance, DLSS 5, quality switching and GPU timing logs, diagnostic ZIP export and the `tools/perf-v9.cjs` CSV converter.
