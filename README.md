# LMB-Minc · V9

**DLSS 切档诊断** · Windows x64 · Direct3D 12

LMB-Minc 是基于 LarpMoreBetter 0.8.1 的社区分支，为 Windows 上的 Xbox Series（GDK）游戏提供兼容运行环境。这个仓库按版本保留源码，方便比较渲染、显存管理和帧时间表现。

## 这个版本做了什么

V9 用于调查游戏内切换 DLSS 画质后帧率持续下降的问题。每次切档都有独立编号，日志保留切换前最多 30 帧及切换后 120 帧，并默认开启 GPU 队列计时。

保持视角和画质设置不变，依次选择 **Quality → Balanced → Quality**，每档至少等待 120 个原生帧。搜索 `V9 reset sample`，按 `id` 分组，负数 `offset` 表示切换前。

采样会增加开销。V9 用于定位慢帧，尚未证实能修复掉帧。显式配置的 `LARP_CARD_TIMES` 优先于自动设置。

| 日志字段 | 含义 |
| --- | --- |
| `gap_us` | 相邻两帧的时间间隔，单位为微秒 |
| `present_us` | CPU 调用 Present 所花的时间 |
| `submit_wait_us` | 提交路径中等待 GPU 的时间 |
| `xefg_markers_us` | XeSS 标记调用耗时，不能代表完整帧生成耗时 |
| `memory_mib` | 本地显存用量、当前预算、共享用量，单位为 MiB |

各计时项可能重叠，不能直接相加。排查时请同时记录原生帧率和生成后的显示帧率。

## 如何做对照测试

在部署好运行文件的目录中打开 PowerShell。以下命令只在当前会话中关闭本版新增功能。退出游戏和启动器后，重新打开 PowerShell 即可用默认设置复测。

```powershell
$env:LARP_RESET_TRACE = "0"
.\larp-launcher.exe
```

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
| [V9](https://github.com/X-Minc/LMB-Minc/tree/V9) **当前** | DLSS 切档诊断 |

## 从源码构建并打包 V9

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
    if (!(Test-Path .\LMB-Minc-V9\.git)) {
        git clone --single-branch --branch V9 https://github.com/X-Minc/LMB-Minc.git LMB-Minc-V9
        if ($LASTEXITCODE) { throw 'Clone failed' }
    }
    Set-Location LMB-Minc-V9
}
if ((git branch --show-current) -ne 'V9') { throw 'Wrong branch' }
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

- 只生成三个程序时运行 `node packaging/minc/build.cjs --build-only`，输出在 `target/programs/V9/`。
- 已准备好工具链和依赖时运行 `node packaging/minc/build.cjs --offline`，禁止运行库下载并使用 Cargo --frozen。Rustup 所需的工具链请提前安装。
- 脚本依次编译 x86-64-v3、Zen 5 两种引擎和图形启动器，生成 BUILD.txt 和 SHA256SUMS.txt，再解压核验所有文件。结果位于 `target/dist/V9/` 下本次构建的独立子目录，包含 ZIP、同名特性 MD 和 ZIP.sha256。构建信息记录当前提交，发布前请确认工作区无未提交的源码改动。
- 不要向仓库提交运行库或成品。实际使用与分发请遵守相应授权。

### openNR 模型选择

在启动器中选择 **Auto**，RTX 50 系使用官方签名 FP8 模型，RTX 20、30、40 系使用指定 SHA-256 的社区 FP16 模型。请将两类模型分开放置，重启游戏后再确认实际加载结果。

## 反馈与来源

反馈问题时请注明分支、显卡、驱动、分辨率、帧生成方式及复现步骤。分享日志前请移除个人路径和账号信息。

本分支基于 [LarpMoreBetter](https://github.com/larp-more-better/larp-more-better) 的 `82a3657`，包含 PR #444 和 openNR 相关改动。项目由 X-Minc 独立维护。许可证和第三方归属详见 [LICENSE](LICENSE) 与 [CREDITS.md](CREDITS.md)。
