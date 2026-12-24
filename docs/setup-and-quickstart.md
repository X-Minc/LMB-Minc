# Setup, Quick Start & Save Migration Guide

Supply your own legally obtained Xbox Series (GDK) title directory, including its executable, `MicrosoftGame.config` and data archives.

## 1. Prerequisites & Folder Layout

Download `larp-more-better-v0.6.0-universal.zip` from [Releases](releases.md). Extract it into a new folder. The package has this layout.

```text
Larp\
├── larp-launcher.exe
├── launcher.cmd
├── configure.cmd
├── ps5-pro.cmd
├── series-s.cmd
├── series-x.cmd
├── options.ini
├── bindings.ini
├── env.ini               (optional overrides)
├── game-dir.txt          (created in setup)
├── cache-v06\            (install-local fallback)
└── bin\
    ├── larp.exe
    ├── larp-znver5.exe
    ├── SDL3.dll
    ├── dlss\
    ├── fsr\
    ├── streamline\
    └── shader-replace\
```

## 2. Step-by-Step First Launch

### Step 1 — Select the title folder

Open **`larp-launcher.exe`**, select the title directory and choose a hardware profile. **PS5 Pro** starts with the monitor's native resolution, uncapped FPS and Balanced DLSS Ray Reconstruction. For command-line setup, use `launcher.cmd` or `configure.cmd`.

### Step 2 — Apply the NVIDIA Shader Heap Fix (NVIDIA GPUs only)
By default, NVIDIA's D3D12 driver limits the shader heap to **512 MiB**, which causes **`exit -2005270523` (`0x887A0005` Device Removed)** right after the loading screen.

Open **Windows PowerShell as Administrator** and run **one** line (replace the path with your actual `Larp\bin\larp.exe` path):

- **For 12 GB+ VRAM cards** (RTX 3060 12GB, 3080 12GB, 3090, 4070+, 5070+, 5080, 5090):
  ```powershell
  & "C:\path\to\Larp\bin\larp.exe" nv-profile --mb 2048
  ```
- **For 8–10 GB VRAM cards** (RTX 3060 Ti, 3070, 3070 Ti, 3080 10GB, 4060, 4060 Ti 8GB):
  ```powershell
  & "C:\path\to\Larp\bin\larp.exe" nv-profile --mb 1024
  ```

*(You can check the current setting anytime without admin rights using `& "C:\path\to\Larp\bin\larp.exe" nv-profile`.)*

### Step 3 — Laptop / Dual-GPU Users: Dedicated GPU Selection
`larp.exe` automatically prefers high-performance hardware D3D12 adapters that support Enhanced Barriers and skips integrated GPUs that lack it. If your laptop still routes `larp.exe` to an iGPU (e.g., `exit -1073740791` / `WaterTarget`), also set it manually:
1. Open **Windows Settings > System > Display > Graphics**.
2. Click **Add desktop app** and select `Larp\bin\larp.exe`.
3. Set GPU preference to **High Performance** (your dedicated RTX / Radeon GPU).

### Step 4 — Choose a profile and memory mode

| GPU VRAM | Recommended Launcher | Recommended `options.ini` | Recommended `F10` Menu Settings |
|---|---|---|---|
| **16–32 GB** (RTX 4080/4090/5070 Ti/5080/5090, RX 7900/9070 XT) | `series-x.cmd` | `stream_budget = default` | DLSS/FSR Quality, Frame Gen 2x–4x, Reflex On |
| **12 GB** (RTX 3060 12GB, 4070, 5070, RX 6700 XT / 9060 XT) | `series-s.cmd` *(or `series-x.cmd` w/ budget)* | `stream_budget = 3000` (if Series X) | DLSS/FSR Quality or Balanced, Frame Gen 2x |
| **8–10 GB** (RTX 3070, 3070 Ti, 3080 10GB, 4060 Ti 8GB) | **`series-s.cmd`** | `stream_budget = 2500` (8 GB cards: auto ≈2500 if unset) | DLSS Quality or Balanced, Frame Gen 2x, Texture Detail Default/-1 |
| **6 GB** (RTX 2060, 3060 Laptop, 4050 Laptop — *tight!*) | **`series-s.cmd`** | `stream_budget = 1500` | DLSS Performance, Texture Detail -2, close browsers/overlays |

On AMD Zen 5 the launcher selects `bin\larp-znver5.exe`. On other supported x86-64-v3 CPUs it selects `bin\larp.exe`. Set `LARP_CPU_VARIANT` in `env.ini` to override it.

Under **Performance → Memory mode**, use **Auto** for full prewarm and RAM-based settings or **Low RAM** for essential prewarm and smaller streaming caches. In game, **F10** opens the Quick Side Panel and **Shift+F10** opens the Classic Menu.

RTX 40 GPUs can use the built-in 3x–6x DLSS Multi Frame Generation unlocker with Auto (#101). Set **MFG Unlocker → Off** to disable it.

### Step 5 — Wait for Shader Precompilation at Startup!
On first launch (or after clearing `cache-v06\`), **all keyboard, mouse, and controller input is intentionally held** until the pipeline compilation counter at the top of the window reaches 100%. Once `play.log` prints:
```text
pipelines: every queued one is made, the title gets its input
```
your controller, keyboard, and mouse will immediately work!

Right after the counter reaches 100%, the title lands on its idle screen, which can look like a plain grey screen that waits for a **Start** press — that is expected, not a hang. Press **Enter** (keyboard) or **Start**/**A** (controller) to continue to the title menu.

---

## 3. Updating and moving the cache

- **Upgrading from v0.5.x.** Extract the new package into a fresh folder. Copy `data\`, `game-dir.txt`, `options.ini`, `bindings.ini` and `env.ini`. Leave `cache-w5-experimental\` behind.
- **Shader and pipeline files.** The launcher uses `%LOCALAPPDATA%\larp-epoch3-frontier\cache-v06\` or an install-local `cache-v06\`. The four packfiles are `shaders.data`, `shaders.index`, `blobs.data` and `blobs.index`. Native Windows pipeline entries are scoped by adapter and driver. Set `LARP_PIPELINE_CACHE_DIR` in `env.ini` to move the compiled pipeline cache.
- **Saves.** The cache and `data\` are separate. Copy both save directories as described below.

## 4. Migrating Saves Between Installations

Saves are **100% compatible** across installations using the standard Xbox GDK save container layout — **as long as you copy BOTH `saves` and `storage` into the exact folder level**:

1. **Close the game completely.**
2. Open the title directory under the old installation’s `data\` folder.
3. Copy **both** the **`saves`** folder and the **`storage`** folder.
4. Paste them directly into **`Larp\data\<title_id>\`** so the final paths are:
   - `Larp\data\<title_id>\saves\`
   - `Larp\data\<title_id>\storage\`

> [!IMPORTANT]
> If you only copy `saves` without `storage`, or accidentally create an extra nested folder (`Larp\data\<title_id>\<title_id>\saves`), the game will treat the profile as empty, start from scratch, and overwrite it! Always keep a backup copy first.

## Neural rendering runtime selection

Enable neural rendering in the graphics settings and restart after changing these environment variables.
Both paths use the installed NGX core for parameter maps. The signed path uses NGX feature calls. The community path calls the pinned model's D3D12 entry points directly.

| Variable | Behavior |
| --- | --- |
| `LARP_DLSS_NR_RUNTIME=official` | Require a valid Windows signature and the existing NGX capability checks. Select the FP8 folder with `LARP_DLSS_NR_BUILD=fp8`. |
| `LARP_DLSS_NR_RUNTIME=auto` | Default. Prefer the signed model. With community opt-in, search the compatibility folders if no official candidate exists or NGX does not offer the signed feature. A failed signature check stops selection. |
| `LARP_DLSS_NR_RUNTIME=opennr` | Select only the pinned community candidate. This requires community opt-in. |
| `LARP_DLSS_NR_ALLOW_COMMUNITY=1` | Permit community selection on native Windows with Turing, Ampere or Ada. Feature creation requires a detected NVIDIA driver of at least 610.88. |
| `LARP_DLSS_NR_SHA256` | Optional additional check. Only openNR 310.9.16.0 with SHA-256 `CDFA6C1EC784867182164C7836F324F087B5C9F374D0C9FE46F54999FEABF3ED` is supported. |

For community mode, put `nvngx_dlssnr.dll` in `bin/dlssnr/fp16` or `bin/dlss-nr-compat`.
An explicit `LARP_DLSS_NR_PATH` or `LARP_DLSS_NR_DIR` takes precedence. Use explicit runtime selection with such overrides.
Keep community DLLs out of shared DLSS and Streamline folders.
Direct mode keeps the real executable identity. If initialization fails, check the openNR Init_Ext result in the log.
The first successful frame logs `first frame evaluated`. External frame generation above the GPU's native capability conflicts with direct mode.

### Windows release

Open `larp-launcher.exe`. RTX 50: Auto (FP8) or FP8 uses the signed NVIDIA model. RTX 20/30/40: Auto (FP16) or FP16 uses the SHA-256-pinned community openNR model.

Use `start-portable.cmd` for portable mode.
