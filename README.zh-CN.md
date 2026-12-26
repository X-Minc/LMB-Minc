# LMB-Minc 1.1.1-rc1

[English](README.md) · **简体中文**

**Windows x64 · Direct3D 12 · 社区维护版**

LMB-Minc 基于 [LarpMoreBetter 0.8.1](https://github.com/larp-more-better/larp-more-better/releases/tag/v0.8.1)，为 Xbox Series（GDK）游戏提供 Windows 兼容运行环境。1.1.1-rc1 是候选版，重点改善城区驾驶时的资源加载，以及切换 DLSS 画质档位后的显存回收。

[快速开始](#快速开始) · [迁移存档和模组](#迁移存档和模组) · [相对 LarpMoreBetter 0.8.1 的变化](#相对-larpmorebetter-081-的变化) · [性能诊断](#性能诊断) · [源码构建](#源码构建)

## 1.1.1-rc1 使用说明

图形启动器和游戏内 F10 菜单共用语言设置，默认**跟随系统**。系统首选语言为简体中文时显示中文，其他情况显示 English。也可以手动选择**简体中文**或 **English**。启动器设置页支持中文名称和英文关键词搜索。升级前请备份个人配置，解压到新目录。

- 在“工具 → 光照设置”中调整光效，修改后重启游戏。点击“使用说明”查看调节建议。灯光射线太长可先将“细光线抑制”调至 20%，灯芯太亮再将“高光压缩”调至 20%。两项默认关闭，前者按相邻像素减弱细亮线，可能影响高亮细节。后者压缩高光，不能修改游戏内部光晕半径或射线长度。
- SDR 和 HDR 各有独立曝光偏移，每档 0.25 EV，与全局曝光相加后限制在 ±2 EV。“重置光照”清除以上四项。
- DLSS 5 预设按强度、结构、色调、皮肤排列。原始 为 100/50/50/50，自然 为 70/40/30/40，增强 为 100/65/60/55。其他组合显示“自定义”。预设只调整参数，需另行启用 DLSS 5。
- 在本版启动器开启 Beer RR 后，可在“光照设置”中恢复开启前的五项设置。再次开启时会更新备份。
- GPU 提交复用同一批次的命令列表容器，按资源索引筛选等待，上传优先利用最合适的剩余空间。工具 → 性能诊断 可查看最近完整采样的帧率、显存用量、预算和共享内存。性能日志 low1_fps 根据当前窗口最慢 1% 帧的平均耗时换算，短窗口可能只包含一帧。实际收益需在同场景测量。

## 游戏内 F10 菜单

在启动器或游戏内按 F10 打开的菜单中，进入 **叠加层与 HUD → 语言**（**Overlay & HUD → Language**）。普通模式即可切换。修改立即生效，并自动保存到 `lmb.toml` 的 `[ui]` 节。选项 `auto`、`zh-CN`、`en` 分别对应跟随系统、简体中文和 English。退出游戏后，启动器会读取 F10 保存的选择。此设置只影响工具界面，不改变游戏对白或字幕。Windows 缺少可用中文字形时，F10 菜单回退到英文。请安装微软雅黑、黑体或宋体之一。

在“图形 → 画质预设”中可切换 5 套内置预设和按文件名排序的前 4 套有效自定义预设。应用后重启游戏以载入整套设置。点“导出预设”可保存到 `presets` 目录，启动器中可重命名、覆盖或删除。请在游戏关闭后管理文件，重新启动游戏会重新读取预设列表。

## 画质预设管理

退出游戏后，打开启动器的 **图形 → 画质预设管理**。调好画质后点“另存当前画质”，输入名称并确认。切换时点目标预设旁的“应用”，再启动游戏。自定义预设可以覆盖保存、重命名或删除。恢复默认画质会保留已保存的预设。

自定义预设记录 DLSS 5、Beer RR、帧生成、光追、辉光、光芒、SDR/HDR 曝光和显存管理设置。可导出当前画质为 TOML 文件，再从另一台电脑导入。请按目标显卡核对显存预算。迁移安装目录时，请备份并复制 `lmb.toml` 和 `presets` 文件夹。

## 快速开始

1. 从 [1.1.1-rc1 候选版](https://github.com/X-Minc/LMB-Minc/releases/tag/v1.1.1-rc1) 下载 `LMB-Minc-1.1.1-rc1-Win64.zip`，完整解压到新目录。压缩包内的 `bin/BUILD.txt` 记录打包和二进制构建提交。GitHub Release 的 **Source code** 提供同版本源码。
2. 双击 `start-portable.cmd` 启动便携版。脚本会在当前目录下创建 `appdata`，用于存放便携环境的应用数据。
3. 在图形启动器中选择自己的游戏目录，确认图形设置后启动游戏。首次安装默认关闭性能悬浮窗和详细诊断。

从 LarpMoreBetter 0.8.1 迁移时，请先备份原有的 `lmb.toml`。可以先用 1.1.1-rc1 的默认设置启动，再逐项迁移个人设置。启动器中的 `0.8.1` 是上游引擎兼容版本。

可以在 PowerShell 中运行 `Get-FileHash .\LMB-Minc-1.1.1-rc1-Win64.zip -Algorithm SHA256`，将输出与 Release 中的 `LMB-Minc-1.1.1-rc1-Win64.zip.sha256` 核对。

## 迁移存档和模组

退出游戏并关闭原启动器，备份原有存档和模组，然后在 LMB-Minc 中选择同一款游戏。确认游戏进度和模组都正常后，再清理旧目录。

### 导入存档

1. 打开 **工具 → 存档管理**。如果 LMB-Minc 中已有存档，先点 **立即备份**。
2. 在 **找到的存档目录** 中核对来源，点击旁边的 **导入**。如果列表里没有旧存档，点击 **从文件夹导入**，选择原游戏的 `saves` 文件夹。使用兼容的 LMB 目录结构时，路径为 `data/<TitleID>/saves/`，其中 `<TitleID>` 是游戏的八位十六进制编号。
3. 启动游戏，载入熟悉的存档核对进度。如果存档依赖特定模组，请先安装所需模组再读档。确认无误前，避免覆盖原存档槽位。

如果原启动器的存档格式不同，仅复制或重命名文件夹可能无法读取。原启动器提供导出功能时，可先用它导出存档。如需撤销导入，进入 **存档管理 → 备份**，恢复导入前的备份。

### 导入模组（MOD）

1. 退出游戏，打开 **模组** 页面，点击 **添加模组**，也可将支持的模组压缩包、文件夹或文件拖入启动器。建议优先使用模组原始 ZIP 包，保留目录结构。
2. 按模组说明安装依赖。需要 VISE 时，请使用完整的 VISE Runner Bundle ZIP 包。安装后在列表中确认模组已启用。
3. 每次添加一个模组，重启游戏检查效果。如有异常，先禁用刚添加的模组，再测试其他模组。

请只安装来源可信的插件。不要复制整个旧启动器目录，也不要覆盖新安装目录中的 `bin` 文件夹。模组是否兼容取决于游戏和加载器版本。

## 相对 LarpMoreBetter 0.8.1 的变化

对比基准是上游 `v0.8.1`（`82a3657`）。下表列出从该版本升级到 1.1.1-rc1 时可用的主要改动与默认行为。

| 范围 | 1.1.1-rc1 的变化 |
| --- | --- |
| DLSS 5 神经渲染 | 加入 PR #444 和 openNR 路径相关改动。启动器的 Auto 模式为 RTX 50 系列选择 FP8，为 RTX 20、30、40 系列选择社区 FP16，加载结果可通过诊断确认。 |
| DLSS 超分辨率 | 设置 `LARP_DLSS_SR_REUSE=1` 可启用兼容的普通 DLSS SR 实例跨上下文复用。画质切档改变内部渲染分辨率时，默认重建 SR 实例，并在后续常规清理周期内按显存压力复查最多三次。 |
| 显存驻留与回收 | 根据预算和压力调节资源管理。在支持的显卡上默认启用 WDDM 驻留优先级，切档复查仅回收空闲资源。 |
| 渲染与调度 | 优化描述符读取等待、临时纹理信息缓存、PSO 编译队列扫描和帧计时。上传缓冲区优先利用剩余空间，光追加速结构的资源表改用哈希集合去重。 |
| 城区驾驶与资源加载 | 默认启用精确复制等待。依赖明确时，图形队列只等待相关的复制任务。无法确定依赖时保留完整等待。 |
| 队列同步 | 默认先轮询内存值，根据最近至少 32 次命中动态调整轮询上限（25–250 微秒），再进入休眠。轮询可能增加 CPU 占用。 |
| 界面语言 | 启动器和 F10 共享语言偏好，支持跟随系统、简体中文和 English，修改后自动保存。 |
| 性能诊断 | 图形启动器新增性能、神经渲染、DLSS 切档和 GPU 计时选项，支持导出诊断 ZIP。源码附带可生成 CSV 的 `tools/perf-v9.cjs`。首次安装默认关闭详细诊断和性能悬浮窗。 |

实际表现取决于驱动、场景和显存压力。与上游 0.8.1 比较时，可以固定路线、画质和帧生成设置，同时观察基础帧率、P99 帧时间和长帧次数。

### 单独关闭优化

下面是新包 `lmb.toml` 中的默认值。排查问题时，在已有的 `[overrides]` 区段中将对应值改为 `"0"`，重启游戏后复测。每次只改一项，便于定位原因。

```toml
[overrides]
LARP_PRECISE_COPY_WAIT = "1"  # 精确复制等待
LARP_FAST_VALUE_WATCH = "1"   # 队列快速轮询
LARP_RESIDENCY_PRIORITY = "1" # 显存驻留优先级
```

**已知问题**
可选 Frame Warp UAV 交换链测试曾在一台 RTX 5060 上返回 `DXGI_ERROR_INVALID_CALL`。关闭两项队列优化后仍能复现，对实际游戏的影响尚未确认。

## 性能诊断

在启动器中打开 **工具 → 性能诊断**，按需要勾选项目，下一次启动游戏时生效。

| 遇到的问题 | 建议开启 | 重点查看 |
| --- | --- | --- |
| 开车时偶发卡顿 | 游戏性能 | 基础帧率、P95/P99 帧时间、长帧次数、资源上传和显存预算 |
| DLSS 5 未按预期工作 | DLSS 5 神经渲染 | 实际后端、调用次数、失败码和历史重置 |
| 切换画质后掉帧 | DLSS 画质切换 | 切换前 30 帧和切换后 120 帧的数据，需要在游戏中实际切档 |
| 需要定位 GPU 耗时 | 详细 GPU 计时 | 图形和计算队列计时。与 DLSS 5 诊断同时开启可记录神经渲染的 GPU 耗时 |

详细 GPU 计时可能影响帧率。复现问题后退出游戏，**在下次启动游戏前**点击 **导出诊断 ZIP**，从 `logs` 目录取出压缩包。完成后可用 **全部关闭** 关闭诊断，性能悬浮窗需单独设为 **关**。

<details>
<summary>将日志导出为 CSV 并解读指标</summary>

解压诊断包，在源码根目录运行以下命令，将示例路径替换为实际日志路径。

```powershell
node tools/perf-v9.cjs "C:\logs\play.log.err"
```

工具按日志内容生成 `.perf.csv`、`.dlss5.csv` 和 `.queues.csv`。画质切换事件请查看原始日志。

- `V9 perf` 与 `V9 dlss5` 可按 `seq` 对齐。`fps` 为基础帧率，`ge40ms` 和 `ge50ms` 分别统计耗时至少 40 毫秒和 50 毫秒的帧数。
- `delta_valid=false` 表示缺少上一组数据。显存数值为采样时的瞬时值，`-1` 表示未知。
- `V9 queues` 约每 5 秒汇总一次。图形与计算队列可并行执行，耗时不能直接相加。`dlss5_samples=0` 表示没有可用的计时样本。

更多字段和诊断说明见 [FEATURES.md](FEATURES.md)。

</details>

## 源码构建

需要 Windows x64、Git、Rustup、Node.js 20+、MSVC x64 和 Windows SDK（含 `dxc.exe`、`rc.exe`）。打包脚本直接使用 Node.js 内置模块，无需执行 `npm install`。

<details>
<summary>检查 Windows 开发环境及补装缺失工具</summary>

在普通 PowerShell 中执行。默认只检查，不调用 WinGet。已有环境的机器看到 Git、Rustup、Node.js、MSVC、SDK 均为 OK 后直接继续。只有提示缺少工具时，才将 `$installMissing` 改为 `$true` 并重跑本段。安装后请重新打开 PowerShell。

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

已有 Visual Studio 但缺少组件时，通过 Visual Studio Installer 修改现有实例，勾选 MSVC x64 和 Windows SDK。SDK 检查使用默认安装路径，自定义路径请在开发者终端用 `Get-Command dxc.exe,rc.exe` 确认。LLVM 可选，缺少 clang-cl 时会使用 Rust 解码器。仅在需要原生 Opus 且缺少 LLVM 时执行 `winget install -e --id LLVM.LLVM --no-upgrade`。

</details>

### 获取源码

在 PowerShell 中执行以下命令，检出与候选发布包对应的源码。已有 1.1.1-rc1 源码时，直接进入仓库根目录。

```powershell
git clone --single-branch --branch v1.1.1-rc1 https://github.com/X-Minc/LMB-Minc.git LMB-Minc-1.1.1-rc1
Set-Location LMB-Minc-1.1.1-rc1
```

只需要编译引擎和启动器时，执行 `node packaging/minc/build.cjs --build-only`，产物位于 `target/programs/1.1.1-rc1/`。制作完整便携包请继续以下步骤。

### 准备运行库和模型

打包脚本按[运行库清单](packaging/minc/runtime.json)校验文件。请自行准备有权使用的两份模型，放入以下位置。脚本不会下载模型。

```text
target/runtime-input/
└── bin/
    ├── dlssnr/fp8/nvngx_dlssnr.dll
    └── dlss-nr-compat/nvngx_dlssnr.dll
```

启动器的 **Auto** 模式为 RTX 50 系列选择 FP8 模型，为 RTX 20、30、40 系列选择社区 FP16 模型。重启游戏后可通过诊断日志确认实际加载的后端。

其他运行库优先从本地目录和 `target/minc-runtime` 缓存读取。缺少文件时，脚本会使用配置的 HTTPS 镜像，未配置镜像时则从上游 0.8.1 发布包提取。校验失败会中止打包。

| 可选环境变量 | 用途 |
| --- | --- |
| `LMB_RUNTIME_DIR` | 指定本地运行库根目录，目录下应包含 `bin` |
| `LMB_MODEL_DIR` | 单独指定模型根目录，保留上方的 `bin` 目录结构 |
| `LMB_RUNTIME_URL` | 指定按清单路径提供非模型文件的 HTTPS 镜像根地址 |

### 校验并打包

```powershell
node packaging/minc/build.cjs --prepare
node packaging/minc/build.cjs
```

第一条命令仅准备并校验运行库。第二条命令会再次校验，编译 x86-64-v3 和 Zen 5 两套引擎及图形启动器，生成 ZIP 并解压复核。发布包、中英文 README、特性说明和 SHA-256 校验文件位于 `target/dist/1.1.1-rc1/` 下本次构建的子目录。

- `--no-upstream` 禁止自动下载上游发布包。
- `--offline` 禁止下载运行库，并使用 Cargo 的 `--frozen` 模式。请提前准备工具链、依赖缓存和运行库。

发布前请核对构建记录中的 Git 提交及工作区改动，并确认第三方文件的分发授权。请勿将运行库或模型提交到源码仓库。

## 问题反馈与致谢

反馈问题时，请附上版本或提交号、显卡型号、驱动版本、分辨率、DLSS 档位、帧生成设置和复现步骤。分享日志前请检查并移除个人路径和账号信息。

本项目由 X-Minc 独立维护，主线源码位于 `master`。许可证与第三方归属见源码中的 [LICENSE](LICENSE) 和 [CREDITS.md](CREDITS.md)，安装包内的对应说明位于 `bin/legal/`。
