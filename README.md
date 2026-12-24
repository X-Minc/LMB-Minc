# LMB-Minc · V10

V10 最终版基于 V10.4。解压到新目录，运行 `start-portable.cmd`，并选择自己的游戏目录。请勿使用旧测试目录里的 `Start-V10.cmd`，该脚本会尝试恢复旧引擎。

默认开启精确复制等待、队列快速轮询和显存驻留优先级管理。首次安装关闭性能悬浮窗与详细诊断。升级时请保留自己的配置，旧配置中的显式选项仍然有效。详见 [V10 变更及回退方式](FEATURES.md)。

**游戏性能与 DLSS 5 图形诊断** · Windows x64 · Direct3D 12

LMB-Minc 是基于 LarpMoreBetter 0.8.1 的社区分支，为 Windows 上的 Xbox Series（GDK）游戏提供兼容运行环境。这个仓库按版本保留源码，方便比较渲染、显存管理和帧时间表现。

在原图形启动器的 **Tools → Performance diagnostics** 打开诊断页。入口显示已开启的项目数。四项默认关闭，独立保存到 lmb.toml，下一次启动游戏时生效。日常启动保留普通错误日志。便携启动脚本只负责启动。

| 启动器选项 | 记录内容 |
| --- | --- |
| Game performance | 约每秒记录原生提交帧率、P50/P95/P99、慢帧、最慢帧绘制量和等待、提交准备、上传量、光追结构构建与更新、纹理创建、PSO 等待和显存预算 |
| DLSS 5 neural rendering | NR 调用、失败、历史重置、最近失败码、最后一次调用后端和路径、深度输入和输出尺寸、CPU 调用平均和峰值耗时 |
| DLSS quality changes | 保留 V9 的切档事件和切换前最多 30 帧、切换后 120 帧的数据 |
| Detailed GPU timing | 图形和计算队列时间戳。与 DLSS 5 诊断同时启用时，另统计 NR 调用区间 GPU 耗时 |

## 使用方法

点击 **Enable all** 或 **Disable all** 批量切换。轻量排查仅打开前两项，详细 GPU 计时可能影响帧率。保持画质不变，先在畅通路段行驶，再经过密集车流，最后回到畅通路段。每段约 30 秒，记下时间和是否切档。

退出游戏后，在下一次启动游戏前点击 **Export diagnostics ZIP**。压缩包保存在 logs 目录，完成后自动定位。它只包含最近一次 logs/play.log.err 中匹配的诊断行，不包括存档、配置或完整日志。**Open logs folder** 打开日志目录。仅启用切档追踪时需要实际切换画质才能产生该项样本。

可选分析工具在源码仓库。解压诊断包后执行 `node tools/perf-v9.cjs 日志文件路径`，按实际数据导出 `.perf.csv`、`.dlss5.csv`、`.queues.csv`。V9 切档样本在原始日志中查看。

## 统计口径

`V9 perf` 和 `V9 dlss5` 使用 seq 对齐。fps 不含插帧。ge40ms 和 ge50ms 分别统计至少 40 和 50 毫秒的帧间隔。delta_valid=false 表示首个窗口缺少增量基线。显存为瞬时值，-1 表示未知。gpu_wait_ms_avg 为提交端等待。

`V9 queues` 约每 5 秒汇总，图形和计算队列可能重叠。dlss5_samples 为零时没有可用计时。dlss5_gpu_ms_per_call 表示 NR 录制区间的平均 GPU 毫秒数，可能包含同步影响，不代表纯推理时间。calls=0 表示窗口内没有调用。NGX_FP8 表示使用 fp8 目录，openNR_FP16 表示社区直接后端。不直接测量车流量、整卡利用率或独立 RR 时间。诊断版未承诺提升帧率。

## 选择分支

各版本按顺序累积改动。点击版本号可切换到对应源码，具体设置见 [本版特性](FEATURES.md)。

| 分支 | 主要变化 |
| --- | --- |
| [V3](https://github.com/X-Minc/LMB-Minc/tree/V3) | DLSS SR 跨上下文复用 |
| [V4](https://github.com/X-Minc/LMB-Minc/tree/V4) | 自适应显存管理 |
| [V5](https://github.com/X-Minc/LMB-Minc/tree/V5) | 描述符读取等待调度 |
| [V6](https://github.com/X-Minc/LMB-Minc/tree/V6) | 渲染临时纹理信息缓存 |
| [V7](https://github.com/X-Minc/LMB-Minc/tree/V7) | PSO 编译队列扫描 |
| [V8](https://github.com/X-Minc/LMB-Minc/tree/V8) | 自适应帧计时 |
| [V9](https://github.com/X-Minc/LMB-Minc/tree/V9) | 游戏性能、DLSS 5 和切档诊断 |
| [V10](https://github.com/X-Minc/LMB-Minc/tree/V10) **Final** | V10.4 / GPU queue, streaming, DLSS |

## 从源码构建并打包 V10

Windows x64，Node.js 20 或更新版本，无需 npm install。无需保存任何旧版 Minc ZIP。完整包需要自备两套模型。请先查看第 3 步中的下载来源。

### 1. 先检查本机环境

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

### 2. 获取源码

在普通 PowerShell 中运行。已经进入本分支根目录时跳过克隆。请使用安装工具后重新打开的窗口。

```powershell
if (!(Test-Path .\apps\larp\Cargo.toml)) {
    if (!(Test-Path .\LMB-Minc-V10\.git)) {
        git clone --single-branch --branch V10 https://github.com/X-Minc/LMB-Minc.git LMB-Minc-V10
        if ($LASTEXITCODE) { throw 'Clone failed' }
    }
    Set-Location LMB-Minc-V10
}
if ((git branch --show-current) -ne 'V10') { throw 'Wrong branch' }
Get-Command node.exe,tar.exe,curl.exe
```

### 3. 准备运行库

只编译程序可以跳到第 4 步。完整包需要自行取得有权使用的两个模型。将它们按以下相对路径放在 `target\runtime-input` 下，或将 `LMB_MODEL_DIR` 设为包含这两个路径的目录。脚本不会下载模型。

- `bin\dlssnr\fp8\nvngx_dlssnr.dll` 为 FP8。
- `bin\dlss-nr-compat\nvngx_dlssnr.dll` 为社区 FP16。

其他文件按 [运行库清单](packaging/minc/runtime.json) 逐个检查。可以直接使用已有运行目录，路径应指向 bin 的上一级。只读取清单中的 DLL 和授权文件，不会读取旧 EXE 或打包个人设置。以下路径是可选项，按需设置，未设置时使用当前项目的 `target\runtime-input`。

```powershell
# $env:LMB_RUNTIME_DIR = Read-Host 'Local runtime root containing bin'
# $env:LMB_MODEL_DIR = Read-Host 'Model root containing bin'
# $env:LMB_RUNTIME_URL = Read-Host 'HTTPS directory containing bin'
node packaging/minc/build.cjs --prepare
```

本地文件优先，其次是本仓库的 `target/minc-runtime` 缓存。设置 HTTPS 镜像后仅下载缺少的非模型文件，镜像应按清单路径提供原文件。镜像失败时停止。未配置镜像且本地运行库不全时，默认自动下载上游 0.8.1 发布包作为运行库来源，校验整包 SHA-256 后只提取缺少的清单项，再逐文件校验。上游无法访问时可使用本地目录或自有镜像。加 `--no-upstream` 可禁用上游整包下载。缺失或校验失败时不生成发布包。

### 4. 编译并打包

首次构建时 Rustup 按 rust-toolchain.toml 选择工具链，Cargo 使用两个工作区的锁文件及本机缓存，按需下载依赖。新目录通常仍需本地编译。下列命令会再次检查运行库，也可以直接执行而跳过单独的预检。

```powershell
node packaging/minc/build.cjs
```

- 只生成三个程序时运行 `node packaging/minc/build.cjs --build-only`，输出在 `target/programs/V10/`。
- 已准备好工具链和依赖时运行 `node packaging/minc/build.cjs --offline`，禁止运行库下载并使用 Cargo --frozen。Rustup 所需的工具链请提前安装。
- 脚本依次编译 x86-64-v3、Zen 5 两种引擎和图形启动器，生成 BUILD.txt 和 SHA256SUMS.txt，再解压核验所有文件。结果位于 `target/dist/V10/` 下本次构建的独立子目录，包含 ZIP、同名特性 MD 和 ZIP.sha256。构建信息记录当前提交，发布前请确认工作区无未提交的源码改动。
- 不要向仓库提交运行库或成品。实际使用与分发请遵守相应授权。

### openNR 模型选择

在启动器中选择 **Auto**，RTX 50 系使用官方签名 FP8 模型，RTX 20、30、40 系使用指定 SHA-256 的社区 FP16 模型。请将两类模型分开放置，重启游戏后再确认实际加载结果。

## 反馈与来源

反馈问题时请注明分支、显卡、驱动、分辨率、帧生成方式及复现步骤。分享日志前请移除个人路径和账号信息。

本分支基于 [LarpMoreBetter](https://github.com/larp-more-better/larp-more-better) 的 `82a3657`，包含 PR #444 和 openNR 相关改动。项目由 X-Minc 独立维护。许可证和第三方归属详见 [LICENSE](LICENSE) 与 [CREDITS.md](CREDITS.md)。
