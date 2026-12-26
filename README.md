# LMB-Minc 1.1.1-rc1

**English** · [简体中文](README.zh-CN.md)

**Windows x64 · Direct3D 12 · Community edition**

LMB-Minc is a Windows compatibility layer for Xbox Series (GDK) games, based on [LarpMoreBetter 0.8.1](https://github.com/larp-more-better/larp-more-better/releases/tag/v0.8.1). This release candidate focuses on asset streaming while driving in cities and reclaiming video memory after DLSS quality changes.

[Quick start](#quick-start) · [Migrating saves and mods](#migrating-saves-and-mods) · [Language and F10](#language-and-f10) · [Changes from LarpMoreBetter 0.8.1](#changes-from-larpmorebetter-081) · [Performance diagnostics](#performance-diagnostics) · [Build from source](#build-from-source)

## Quick start

1. Download `LMB-Minc-1.1.1-rc1-Win64.zip` from the [release page](https://github.com/X-Minc/LMB-Minc/releases/tag/v1.1.1-rc1). Extract the entire archive into a new folder. The package and binary build commits are in `bin/BUILD.txt`. The **Source code** links on GitHub point to the release tag.
2. Double-click `start-portable.cmd`. The script creates an `appdata` folder inside the installation directory for portable application data.
3. Select your own game folder in the launcher, review the graphics settings and start the game. The performance HUD and detailed diagnostics are off on a fresh install.

To verify the download, run `Get-FileHash .\LMB-Minc-1.1.1-rc1-Win64.zip -Algorithm SHA256` in PowerShell and compare the result with `LMB-Minc-1.1.1-rc1-Win64.zip.sha256` on the release page.

Before upgrading, back up `lmb.toml` and the `presets` folder. If you are migrating from LarpMoreBetter 0.8.1, try the new defaults first and transfer your settings one at a time. The launcher displays `0.8.1` as the upstream engine compatibility version.

## Migrating saves and mods

Close the game and the previous launcher. Back up the original saves and mods, then select the same game in LMB-Minc. Keep the old installation until you have verified your progress and mods.

### Import saves

1. Open **Tools → Save manager**. If you already have saves in LMB-Minc, click **Back up now**.
2. Under **Found save folders**, click **Import** next to the correct source. If it is missing, choose **Import from folder** and select the old game's `saves` folder. For a compatible LMB installation, look under `data/<TitleID>/saves/`, where `<TitleID>` is the game's eight-digit hexadecimal ID.
3. Start the game and load a familiar save to check your progress. If the save used mods, install its required dependencies before loading it. Avoid saving over the original slot until you have verified the result.

If the old launcher stores saves in a different format, copying or renaming the folder may not make them compatible. Use its export feature if available. To undo an import, open **Save manager → Backups** and restore your previous backup.

### Import mods

1. Close the game. In **Mods**, click **+ Add Mod** or drag a supported mod archive, folder or file into the launcher. Use the original mod ZIP when available to preserve the directory structure.
2. Install any required dependencies. For mods that require VISE, use the complete VISE Runner Bundle ZIP. Check that the mod is enabled in the list.
3. Add one mod at a time and restart the game to test it. If a mod causes a problem, disable it before trying the next one.

Use only trusted plugins. Do not copy the entire old launcher or overwrite the new installation's `bin` folder. Mod compatibility depends on the game and loader versions.

## Language and F10

Open **Overlay & HUD → Language** in the launcher or press **F10** in game and open the same section. The setting is available in standard mode. Both interfaces share one preference and save changes automatically under `[ui]` in `lmb.toml`.

| Option | Saved value | Behavior |
| --- | --- | --- |
| Follow system (default) | `auto` | Uses Simplified Chinese when it is the preferred system language and English otherwise. |
| English | `en` | Always uses English. |
| 简体中文 | `zh-CN` | Always requests Simplified Chinese. |

The interface changes immediately. After the game closes, the launcher reads the choice saved in F10. This setting leaves game dialogue and subtitles unchanged. The launcher accepts Chinese names and English keywords in settings search. If Windows lacks Chinese glyphs, F10 falls back to English. Install Microsoft YaHei, SimHei or SimSun for Chinese text.

### Graphics presets

In F10, **Graphics → Picture presets** offers five built-in presets and the first four valid custom presets sorted by filename. Restart the game after applying a preset to load all settings. Export a preset to save it in `presets`. The game refreshes the list at launch.

Close the game before managing presets in the launcher's **Graphics** tab. Save the current settings under a new name or apply an existing preset before starting the game. You can overwrite, rename or delete custom presets. Restoring default graphics settings keeps saved presets.

Presets include DLSS 5, Beer RR, frame generation, ray tracing, bloom, light rays, SDR/HDR exposure and memory management. Export your current settings as TOML to transfer them to another PC. Check the VRAM budget on the destination GPU.

### Lighting and rendering

- Open **Tools → Lighting** and restart the game after making changes. The in-app guide explains the controls. For long light streaks, try 20% thin-line suppression. If light sources still look too bright, try 20% highlight compression. Both default to off. Suppression uses neighboring pixels and may soften bright detail. Compression reduces highlights without changing the game's halo radius or ray length.
- SDR and HDR have separate exposure offsets in 0.25 EV steps. The combined offset and global exposure are limited to ±2 EV. Resetting lighting clears both offsets and the two controls above.
- DLSS 5 presets use strength, structure, tone and skin, in that order. Original uses 100/50/50/50, Natural uses 70/40/30/40 and Enhanced uses 100/65/60/55. Other combinations appear as Custom. Enable DLSS 5 separately.
- When you enable Beer RR in this launcher, it backs up five settings. Restore them from the lighting page. Enabling Beer RR again replaces that backup.
- GPU submissions reuse command list containers within a batch, filter waits by resource index and favor the best available upload space. **Tools → Performance diagnostics** shows the latest complete sample of frame rate, VRAM usage, budget and shared memory. `low1_fps` uses the average duration of the slowest 1% of frames in the current window. A short window may include only one such frame.

## Changes from LarpMoreBetter 0.8.1

The baseline is upstream `v0.8.1` (`82a3657`).

| Area | Changes in 1.1.1-rc1 |
| --- | --- |
| DLSS 5 neural rendering | Includes changes from PR #444 and the openNR path. Auto selects FP8 on RTX 50 and community FP16 on RTX 20, 30 and 40 GPUs. Check diagnostics for the actual backend. |
| DLSS Super Resolution | Set `LARP_DLSS_SR_REUSE=1` to reuse compatible standard SR instances across contexts. By default, a change in internal resolution rebuilds the SR instance. Regular cleanup checks memory pressure up to three more times. |
| VRAM residency | Resource management adapts to budget and pressure. WDDM residency priority is enabled by default on supported GPUs. Post-switch checks reclaim idle resources only. |
| Rendering and scheduling | Improves descriptor waits, temporary texture metadata caching, PSO queue scans and frame timing. Uploads reuse available space. Hash sets deduplicate ray-tracing acceleration structure resources. |
| City driving and streaming | Precise copy waits are enabled by default. The graphics queue waits only for relevant copies when dependencies are known and falls back to a full wait otherwise. |
| Queue synchronization | Polls memory before sleeping. The polling limit adapts between 25 and 250 microseconds using at least 32 recent hits. This can increase CPU use. |
| Language | The launcher and F10 share the same automatically saved language setting. |
| Diagnostics | Adds performance, neural rendering, DLSS quality switching and GPU timing options, ZIP export and the `tools/perf-v9.cjs` CSV converter. Detailed diagnostics and the HUD default to off on fresh installs. |

Results vary with drivers, workload and memory pressure. Compare the same route, graphics settings and frame generation mode. Track base FPS, P99 frame time and long frames.

### Disable individual optimizations

These are the defaults in the packaged `lmb.toml`. To isolate a problem, change one value at a time to `"0"` in the existing `[overrides]` section and restart the game.

```toml
[overrides]
LARP_PRECISE_COPY_WAIT = "1"  # Precise copy waits
LARP_FAST_VALUE_WATCH = "1"   # Fast queue polling
LARP_RESIDENCY_PRIORITY = "1" # VRAM residency priority
```

**Known issue**

An optional Frame Warp UAV swap-chain test returned `DXGI_ERROR_INVALID_CALL` on one RTX 5060 even with both queue optimizations disabled. The impact on gameplay is unknown.

## Performance diagnostics

Open **Tools → Performance diagnostics**. Selected options take effect on the next launch.

| Symptom | Enable | Check |
| --- | --- | --- |
| Stuttering while driving | Game performance | Base FPS, P95/P99 frame times, long frames, uploads and VRAM budget |
| Unexpected DLSS 5 behavior | DLSS 5 neural rendering | Active backend, call counts, error codes and history resets |
| FPS drops after a quality change | DLSS quality switching | The 30 frames before and 120 frames after an in-game quality change |
| High GPU time | Detailed GPU timing | Graphics and compute queues. Enable DLSS 5 diagnostics too for neural rendering GPU time. |

Detailed GPU timing can reduce FPS. After reproducing the issue, exit the game and export the diagnostics ZIP **before starting another session**. Find the archive in `logs`. Turn off all diagnostics when finished and switch the performance HUD off separately.

<details>
<summary>Export logs to CSV and interpret the metrics</summary>

Extract the archive and run this command from the source root, substituting your log path.

```powershell
node tools/perf-v9.cjs "C:\logs\play.log.err"
```

The tool generates `.perf.csv`, `.dlss5.csv` and `.queues.csv` as data permits. See the raw log for quality changes.

- Match `V9 perf` and `V9 dlss5` by `seq`. `fps` is the base frame rate. `ge40ms` and `ge50ms` count frames lasting at least 40 and 50 ms respectively.
- `delta_valid=false` means there was no previous sample. VRAM values are snapshots. `-1` means unknown.
- `V9 queues` summarizes about five seconds at a time. Graphics and compute can overlap, so adding their durations overstates elapsed time. `dlss5_samples=0` means no timing samples were available.

See [FEATURES.md](FEATURES.md) for additional fields and diagnostic notes.

</details>

## Build from source

Use Windows x64, Git, Rustup, Node.js 20 or later, MSVC x64 and the Windows SDK with `dxc.exe` and `rc.exe`. The packaging script uses built-in Node.js modules and needs no `npm install`.

<details>
<summary>Check Windows development tools and install missing components</summary>

Run the following in PowerShell. The default check does not invoke WinGet. If Git, Rustup, Node.js, MSVC and the SDK all report OK, continue. If tools are missing, set `$installMissing` to `$true` and rerun the block. Reopen PowerShell after installation.

```powershell
$ErrorActionPreference = 'Stop'
$installMissing = $false
function Install-MissingTool([string]$id, [string[]]$extra = @()) {
    if (!$installMissing) { Write-Warning "Missing: $id"; return }
    winget install -e --id $id --no-upgrade @extra
    if ($LASTEXITCODE -ne 0) { throw "Check installation: $id" }
}
$env:Path += ";$HOME\.cargo\bin;$env:ProgramFiles\Git\cmd;$env:ProgramFiles\LLVM\bin"
if (!(Get-Command git.exe -ErrorAction SilentlyContinue)) { Install-MissingTool Git.Git }
else { Write-Output 'Git OK' }
if (!(Get-Command rustup.exe -ErrorAction SilentlyContinue)) { Install-MissingTool Rustlang.Rustup }
else { Write-Output 'Rustup OK' }
if (!(Get-Command node.exe -ErrorAction SilentlyContinue)) { Install-MissingTool OpenJS.NodeJS.LTS }
elseif ([int]((node --version).TrimStart('v').Split('.')[0]) -lt 20) { Write-Warning 'Node.js 20+ required' }
else { Write-Output 'Node.js OK' }
$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$vs = $null
if (Test-Path $vswhere) {
    $vs = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    if (!$vs) { Write-Warning 'Modify Visual Studio: add MSVC x64 and Windows SDK' }
    else { Write-Output "MSVC OK: $vs" }
} else {
    Install-MissingTool Microsoft.VisualStudio.2022.BuildTools @('--override','--wait --passive --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended --add Microsoft.VisualStudio.Component.Windows11SDK.26100')
}
$sdk = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\dxc.exe" -ErrorAction SilentlyContinue |
    Where-Object { Test-Path "$($_.DirectoryName)\rc.exe" } | Select-Object -Last 1
if ($sdk) { Write-Output "SDK OK: $($sdk.DirectoryName)" }
else { Write-Warning 'Check Windows SDK (x64 dxc.exe and rc.exe)' }
if (!(Get-Command clang-cl.exe -ErrorAction SilentlyContinue)) { Write-Output 'Optional LLVM missing: Rust Opus fallback' }
```

For an existing Visual Studio installation, use Visual Studio Installer to add MSVC x64 and the Windows SDK. The check assumes the default SDK path. For custom installations, run `Get-Command dxc.exe,rc.exe` in a developer shell. Without clang-cl, the build uses the Rust Opus decoder. If you need native Opus and lack LLVM, run `winget install -e --id LLVM.LLVM --no-upgrade`.

</details>

### Get the source

Check out the release tag in PowerShell or enter the root of your existing 1.1.1-rc1 checkout.

```powershell
git clone --single-branch --branch v1.1.1-rc1 https://github.com/X-Minc/LMB-Minc.git LMB-Minc-1.1.1-rc1
Set-Location LMB-Minc-1.1.1-rc1
```

To compile only the engines and launcher, run `node packaging/minc/build.cjs --build-only`. Outputs go under `target/programs/1.1.1-rc1/`. For a complete portable ZIP, continue below.

### Prepare runtime files and models

The builder verifies files against the [runtime manifest](packaging/minc/runtime.json). Supply both models under licenses that allow your use. The builder does not download them.

```text
target/runtime-input/
└── bin/
    ├── dlssnr/fp8/nvngx_dlssnr.dll
    └── dlss-nr-compat/nvngx_dlssnr.dll
```

Auto selects FP8 on RTX 50 and community FP16 on RTX 20, 30 and 40 GPUs. Restart the game and check the diagnostic log for the loaded backend.

The builder checks the local directory and `target/minc-runtime` cache first. It can fetch missing runtime files from an HTTPS mirror or extract them from the upstream 0.8.1 release. A checksum failure stops packaging.

| Optional variable | Purpose |
| --- | --- |
| `LMB_RUNTIME_DIR` | Local runtime root containing `bin` |
| `LMB_MODEL_DIR` | Separate model root with the same `bin` layout |
| `LMB_RUNTIME_URL` | HTTPS mirror serving non-model files at their manifest paths |

### Verify and package

```powershell
node packaging/minc/build.cjs --prepare
node packaging/minc/build.cjs
```

The first command prepares and verifies runtime files. The second verifies again, builds the x86-64-v3 and Zen 5 engines and the launcher, creates the ZIP and checks every extracted file. Find the archive, both READMEs, feature notes and SHA-256 checksum in the new subdirectory under `target/dist/1.1.1-rc1/`.

- `--no-upstream` prevents automatic downloads of the upstream release.
- `--offline` disables runtime downloads and uses Cargo's `--frozen` mode. Prepare the toolchain, dependency cache and runtime files first.

Before publishing, check the commit IDs, local changes and redistribution rights for third-party files. Keep runtime libraries and models out of the source repository.

## Feedback and credits

Include the version or commit, GPU, driver, resolution, DLSS mode, frame generation settings and reproduction steps. Remove personal paths and account details before sharing logs.

X-Minc independently maintains this project on `master`. See [LICENSE](LICENSE) and [CREDITS.md](CREDITS.md) in the source tree or `bin/legal/` in the portable package.
