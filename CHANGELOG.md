# LMB-Minc changelog

[User guide](README.md) · [简体中文使用指南](README.zh-CN.md) · [Build instructions](BUILD.md)

## [1.2.0](https://github.com/X-Minc/LMB-Minc/releases/tag/v1.2.0)

- Configure graphics before choosing a game folder. Review VRAM estimates, input resolution and menu frame limits. Added driving diagnostics and GPU resource reuse controls.
- The launcher supports SDL and XInput. BetterJoy users can prefer the virtual Xbox controller. Button tracing is under performance diagnostics.
- Preview and back up mod changes. Preserve disabled entries during updates and retain nested companion files.
- 支持先设置后选择游戏目录，显示显存估算、内部尺寸和菜单帧率选项。新增驾驶性能诊断与资源复用控制，保留 1.1.0 Hotfix 的 Beer RR 修复。
- 启动器支持 SDL 和 XInput。BetterJoy 用户可优先使用虚拟 Xbox 手柄，按键诊断位于性能诊断页。
- 模组导入支持预览和备份。更新保留停用状态，并保留配套配置的相对路径。

## [1.1.0](https://github.com/X-Minc/LMB-Minc/releases/tag/v1.1.0)

### Beer RR hotfix

Beer RR (RR RAW) could remain inactive when the GPU memory budget triggered automatic heap sharing. Water reflection snapshots now use copy barriers compatible with buffers that lack UAV support. The engine keeps reflection resources separate while allowing other eligible resources to share memory. If it cannot verify the reflection allocation path, the shared-pool configuration falls back to standard Ray Reconstruction.

Install the updated 1.1.0 ZIP and restart the game with Beer RR enabled on a supported RTX GPU. In `logs/play.log.err`, `LARP_RR_RAW_ARM ok=1` confirms initialization. Look for `LARP_RR_RAW_STAMP_VERDICT` with `raw=true` to confirm use on a rendered frame.

### Beer RR 修复

修复了显存预算触发自动共享内存池时 Beer RR（RR RAW）无法启用的问题。同时修复了水面反射快照对不支持 UAV 的缓冲区使用无效同步指令的问题。引擎会单独分配反射所需资源，其他符合条件的资源仍可共享显存。如果无法验证反射资源的分配路径，共享池模式下会回退到常规光线重建。

请下载更新后的 1.1.0 压缩包，在支持的 RTX 显卡上开启 Beer RR 并重启游戏。`logs/play.log.err` 中的 `LARP_RR_RAW_ARM ok=1` 表示初始化成功。要确认实际渲染帧使用了原始反射，请查看 `LARP_RR_RAW_STAMP_VERDICT` 中是否出现 `raw=true`。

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
