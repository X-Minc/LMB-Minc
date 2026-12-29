# LMB-Minc 1.2.0

**English** · [简体中文](https://github.com/X-Minc/LMB-Minc/releases/download/v1.2.0/README.zh-CN.md) · [Changelog](https://github.com/X-Minc/LMB-Minc/releases/download/v1.2.0/CHANGELOG.md) · [Build from source](https://github.com/X-Minc/LMB-Minc/releases/download/v1.2.0/BUILD.md)

LMB-Minc runs Xbox Series (GDK) games on Windows x64 with Direct3D 12. It is based on [LarpMoreBetter 0.8.1](https://github.com/larp-more-better/larp-more-better/releases/tag/v0.8.1). Supply your own game files.

**1.2.0** · [Check Beer RR](#beer-rr-hotfix) · [Language](#language) · [Graphics presets](#graphics-presets) · [Lighting and rendering](#lighting-and-rendering)

## Quick start

1. Download [LMB-Minc-1.2.0-Win64.zip](https://github.com/X-Minc/LMB-Minc/releases/download/v1.2.0/LMB-Minc-1.2.0-Win64.zip) and extract the entire archive to a new folder.
2. Run `start-portable.cmd`. It creates an `appdata` folder in the installation directory.
3. Review settings in the launcher. Use the button below **Play** to add your game folder when ready. The performance HUD and detailed diagnostics are off by default.

To verify the download, run `Get-FileHash .\LMB-Minc-1.2.0-Win64.zip -Algorithm SHA256` in PowerShell and compare the result with the [checksum](https://github.com/X-Minc/LMB-Minc/releases/download/v1.2.0/LMB-Minc-1.2.0-Win64.zip.sha256).

### Upgrading from 1.0.0, 1.1.0 or 1.1.0 Hotfix

Close the game and launcher. Back up saves, mods, `lmb.toml` and the `presets` folder if present. Start with the new defaults, then restore your settings and presets. Keep the old installation until you verify your saves and mods. The launcher may display `0.8.1` for upstream engine compatibility. See `bin/BUILD.txt` for the package version.

The launcher and game use the incoming controller layout. If you use BetterJoy, set the face buttons there and select **Controls → Controller backend → Prefer XInput**. When the virtual Xbox controller disconnects, SDL takes over.

## Language

In the launcher or in the **F10** menu, open **Overlay & HUD → Language**. Standard mode supports all three choices. Follow system (`auto`) uses Simplified Chinese when it is the preferred system language and English otherwise. You can also select English (`en`) or Simplified Chinese (`zh-CN`).

Both interfaces save the preference under `[ui]` in `lmb.toml`. The launcher reads changes made in F10 when the game closes. Game dialogue and subtitles stay unchanged. If F10 falls back to English, install Microsoft YaHei, SimHei or SimSun.

## Graphics presets

| Task | Where to go |
| --- | --- |
| Save or edit a preset | Close the game and open **Graphics** in the launcher. Save the current settings under a new name, or overwrite, rename or delete a custom preset. Restoring defaults keeps saved presets. |
| Switch in game | In **F10 → Graphics → Graphics Preset**, select one of five built-in presets or the first four valid custom presets sorted by filename. Restart the game to apply all settings. |
| Transfer settings | Export a TOML file, then import it in the launcher. F10 exports to `presets` and refreshes the list at startup. Check the VRAM budget on the destination PC. |
| Check VRAM | Review the estimate and internal render size as you change settings. The bar ends at the GPU’s total VRAM. Compare actual usage in Performance diagnostics. |

Custom presets store display and graphics options together, including DLSS 5, Beer RR, frame generation, ray tracing, lighting, SDR/HDR exposure and memory settings. The monitor selection stays local.

## Lighting and rendering

Open **Tools → Lighting**. Try one change at a time, then restart the game.

| Symptom | First adjustment |
| --- | --- |
| Long, fine streaks around lamps | Try 20% thin-line suppression. Higher values can soften bright details. |
| The light source is too bright | Try 20% highlight compression. It affects brightness without changing the halo radius. |
| The entire scene is too bright or dark | Adjust SDR or HDR exposure in 0.25 EV steps. The combined offset and global exposure are limited to ±2 EV. |

Both suppression and compression default to off. Resetting lighting clears these controls and both exposure offsets. When you enable **Beer RR** in the launcher, it backs up five settings. Restore them on the lighting page. Enabling Beer RR again replaces that backup.

Enable **DLSS 5** separately. The Original, Natural and Enhanced presets set strength, structure, tone and skin to `100/50/50/50`, `70/40/30/40` and `100/65/60/55` respectively. Other combinations appear as Custom.

### Beer RR hotfix

Beer RR can now start when the game shares GPU memory heaps. The engine allocates reflection resources separately. If it cannot verify that allocation path, it falls back to standard Ray Reconstruction. This build also fixes synchronization when the game copies water reflection data.

On a supported RTX GPU, enable Beer RR in the launcher and restart the game. In `logs/play.log.err`, `LARP_RR_RAW_ARM ok=1` confirms initialization. To check whether a frame actually used Beer RR, look for `raw=true` on a `LARP_RR_RAW_STAMP_VERDICT` line.

## Migrating saves and mods

**Saves.** Open **Tools → Save manager** and select **Back up now**. Under **Found save folders**, choose **Import**, or use **Import from folder** and select the original `saves` folder. Compatible installations use `data/<TitleID>/saves/`. If the format differs, use the old launcher's export feature. To roll back, open **Save manager → Backups**.

**Mods.** Close the game. Open **Mods → + Add Mod** or drag in a trusted archive, folder or file. Review the destinations before confirming. Updates preserve disabled entries and nested configuration folders. Install dependencies, including the full VISE Runner Bundle ZIP if required. Enable and test one mod at a time. Keep the new `bin` folder intact. Before loading a save that depends on mods, restore those mods first.

## Performance diagnostics

Open **Tools → Performance diagnostics** for the latest complete sample of frame rate, VRAM usage, budget and shared memory. Enable only the relevant diagnostics for the next launch.

| Symptom | Enable | Check |
| --- | --- | --- |
| Stuttering while driving | Game performance | Base FPS, P95/P99 frame times, long frames, uploads and VRAM budget |
| Unexpected DLSS 5 behavior | DLSS 5 neural rendering | Active backend, call counts, error codes and history resets |
| FPS drops after a quality change | DLSS quality switching | The 30 frames before and 120 frames after an in-game quality change |
| High GPU time | Detailed GPU timing | Graphics and compute queues. Enable DLSS 5 diagnostics too for neural rendering GPU time. |
| Stutters while driving | Driving diagnostics | Per-frame submission times, ray tracing allocations and XeSS results. |
| Button behavior changes on the map | Controller button diagnostics | Input devices, button changes and map state. |

Detailed GPU timing can reduce FPS. After reproducing the issue, exit the game and export the diagnostics ZIP **before starting another session**. Find the archive in `logs`. Turn off all diagnostics when finished and switch the performance HUD off separately.

For CSV reports, run `node tools/perf-v9.cjs "C:\logs\play.log.err"` from the portable package or source directory with your extracted log path. See the [diagnostic field reference](https://github.com/X-Minc/LMB-Minc/blob/v1.2.0/FEATURES.md) for details.

<details>
<summary>Troubleshooting and known issue</summary>

These are the defaults in the packaged `lmb.toml`. To isolate a problem, change one value at a time to `"0"` in the existing `[overrides]` section and restart the game.

```toml
[overrides]
LARP_PRECISE_COPY_WAIT = "1"  # Precise copy waits
LARP_FAST_VALUE_WATCH = "1"   # Fast queue polling
LARP_RESIDENCY_PRIORITY = "1" # VRAM residency priority
```

**Known issue**

An optional Frame Warp UAV swap-chain test returned `DXGI_ERROR_INVALID_CALL` on one RTX 5060 even with both queue optimizations disabled. The impact on gameplay is unknown.

</details>

## Feedback and credits

Include the version or commit, GPU, driver, resolution, DLSS mode, frame generation settings and reproduction steps. Remove personal paths and account details before sharing logs.

X-Minc independently maintains this project on `master`. See [LICENSE](https://github.com/X-Minc/LMB-Minc/blob/v1.2.0/LICENSE) and [CREDITS.md](https://github.com/X-Minc/LMB-Minc/blob/v1.2.0/CREDITS.md) in the source tree or `bin/legal/` in the portable package.
