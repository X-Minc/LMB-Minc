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

适用于 Windows x64。只编译 EXE 可跳过第 2、5 步。生成完整 ZIP 还需要自己保存的 **V9 原始发布包**，用于提供运行库、两套模型、配置、许可和启动脚本。仓库没有这些二进制文件，也没有配置下载地址。无需旧机器的 Cargo 缓存或本地打包脚本。

### 1. 先检查本机环境

在普通 PowerShell 中执行。默认只检查，不调用 WinGet。已有环境的机器看到 Git、Rustup、MSVC、SDK 均为 OK 后直接继续。只有提示缺少工具时，才将 `$installMissing` 改为 `$true` 并重跑本段。安装后请重新打开 PowerShell。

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

### 2. 查找并校验原包

仅打包时需要这一步。已有匹配的本地副本时直接复用。首次运行会按原文件名检查当前目录、当前目录下的 `releases\V9` 和用户下载目录。找不到时，请在提示符后粘贴原始 ZIP 的完整路径，包含文件名。路径不存在和 SHA-256 不匹配会分别提示。若没有原包，可跳过第 2 和第 5 步，只编译 EXE。

```powershell
$ErrorActionPreference = 'Stop'
$file = 'LarpMoreBetter-0.8.1-PR444-openNR-Auto-FP8-FP16-ResetTrace-V9-Win64.zip'
$base = "$HOME\Downloads\LMB-V9-base.zip"
$expected = 'f162b127ea2130d45e7b0847a726caf17a5f47c2c5153cbbc1ca32fc772070fd'
if (Test-Path -LiteralPath $base -PathType Leaf) {
    if ((Get-FileHash -LiteralPath $base).Hash -ne $expected) { throw "Unexpected SHA256, check $base" }
    Write-Output "Reusing $base"
} else {
    $source = @(
        "$PWD\$file"
        "$PWD\releases\V9\$file"
        "$HOME\Downloads\$file"
    ) | Where-Object { Test-Path -LiteralPath $_ -PathType Leaf } | Select-Object -First 1
    if (!$source) {
        $source = (Read-Host "Enter full path to V9 ZIP ($file)").Trim().Trim('"')
    }
    if (!$source -or !(Test-Path -LiteralPath $source -PathType Leaf -ErrorAction SilentlyContinue)) {
        throw "ZIP file not found: $source"
    }
    if ((Get-FileHash -LiteralPath $source).Hash -ne $expected) { throw "Unexpected V9 SHA256: $source" }
    New-Item -ItemType Directory -Force "$HOME\Downloads" | Out-Null
    Copy-Item -LiteralPath $source -Destination $base
    Write-Output "Prepared $base"
}
```

### 3. 拉取源码并检查依赖

在同一个普通 PowerShell 窗口中依次执行第 3 至 5 步。已有 V9 工作区时从仓库根目录开始，否则在准备存放源码的父目录运行。以下命令复用当前用户的 Rust 工具链和 Cargo 缓存，仅补装缺失的指定工具链或组件。

新目录一般需要重新编译。看到 `Compiling` 表示本地编译，`Downloading` 才表示下载。这里只检查两个程序的构建依赖，跳过全工作区的 `cargo fetch`。离线检查通过时使用 `--frozen`，失败时使用 `--locked` 允许 Cargo 按需联网。若锁文件不匹配，构建仍会停止。

```powershell
$ErrorActionPreference = 'Stop'
function Assert-BuildExit { if ($LASTEXITCODE -ne 0) { throw "Command failed ($LASTEXITCODE)" } }
$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$vs = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (!$vs) { throw 'Missing MSVC x64' }
Import-Module "$vs\Common7\Tools\Microsoft.VisualStudio.DevShell.dll"
Enter-VsDevShell -VsInstallPath $vs -SkipAutomaticLocation -DevCmdArguments "-arch=x64 -host_arch=x64"
$env:Path += ";$HOME\.cargo\bin;$env:ProgramFiles\Git\cmd;$env:ProgramFiles\LLVM\bin"
$env:DXC = (Get-Command dxc.exe).Source
Get-Command git.exe,rustup.exe,cl.exe,link.exe,rc.exe,dxc.exe,tar.exe
if (Get-Command clang-cl.exe -ErrorAction SilentlyContinue) { Get-Command llvm-lib.exe }
if (!(Test-Path .\apps\larp\Cargo.toml)) {
    if (!(Test-Path .\LMB-Minc-V9\.git)) {
        git clone --single-branch --branch V9 https://github.com/X-Minc/LMB-Minc.git LMB-Minc-V9
        Assert-BuildExit
    }
    Set-Location LMB-Minc-V9
}
$root = $PWD.Path
if ((git branch --show-current) -ne 'V9') { throw 'Wrong branch' }
$commit = git rev-parse HEAD
Assert-BuildExit
$triple = 'x86_64-pc-windows-msvc'
$toolchain = "1.98.1-$triple"
$installed = rustup toolchain list
Assert-BuildExit
if (!($installed -match "^$toolchain(\s|$)")) {
    rustup toolchain install $toolchain --profile minimal --component rustfmt,clippy
    Assert-BuildExit
}
$components = rustup component list --installed --toolchain $toolchain
Assert-BuildExit
foreach ($component in 'rustfmt','clippy') {
    if ($components -notcontains "$component-$triple") {
        rustup component add --toolchain $toolchain $component
        Assert-BuildExit
    }
}
rustc -Vv
Assert-BuildExit
function Get-CargoOptions([string]$package) {
    cargo tree --locked --offline -p $package --target $triple --edges normal,build > $null
    if ($LASTEXITCODE -eq 0) { return '--frozen' }
    Write-Warning "Offline check failed for $package. Cargo may use the network."
    return '--locked'
}
$engineMode = Get-CargoOptions larp
Push-Location launcher
try { $launcherMode = Get-CargoOptions larp-launcher } finally { Pop-Location }
Write-Output "Engine $engineMode / Launcher $launcherMode"
```

### 4. 编译两个引擎和图形启动器

切换 CPU 参数前先保存上一个 EXE。启动器在自己的目录中构建，保留静态 CRT 配置。

```powershell
$out = (New-Item -ItemType Directory -Path "$root\target\V9-$(Get-Date -Format yyyyMMdd-HHmmss)" -Force).FullName
$oldFlags = $env:RUSTFLAGS
try {
    foreach ($cpu in 'x86-64-v3','znver5') {
        $env:RUSTFLAGS = "-C target-cpu=$cpu"
        cargo build $engineMode --release --target $triple -p larp --bin larp --target-dir "$root\target"
        Assert-BuildExit
        Copy-Item "$root\target\$triple\release\larp.exe" "$out\$cpu.exe"
    }
} finally { $env:RUSTFLAGS = $oldFlags }
Push-Location launcher
try {
    cargo build $launcherMode --release -p larp-launcher --bin larp-launcher --target-dir "$root\launcher\target"
    Assert-BuildExit
    Copy-Item .\target\release\larp-launcher.exe $out
} finally { Pop-Location }
Get-ChildItem "$out\*.exe"
```

### 5. 生成 ZIP、特性说明和校验文件

解压已校验的原包，替换三个 EXE，更新构建信息及校验清单。提交号只标识已提交的代码。

```powershell
$base = "$HOME\Downloads\LMB-V9-base.zip"
if ((Get-FileHash -LiteralPath $base).Hash -ne 'f162b127ea2130d45e7b0847a726caf17a5f47c2c5153cbbc1ca32fc772070fd') { throw 'Wrong base ZIP' }
$folder = 'LarpMoreBetter-0.8.1'
$pkg = "$out\$folder"
tar.exe -xf $base -C $out
Assert-BuildExit
Copy-Item "$out\x86-64-v3.exe" "$pkg\bin\larp.exe" -Force
Copy-Item "$out\znver5.exe" "$pkg\bin\larp-znver5.exe" -Force
Copy-Item "$out\larp-launcher.exe" "$pkg\larp-launcher.exe" -Force
Push-Location $pkg
try {
    $info = Get-Content bin\BUILD.txt | Where-Object { $_ -notmatch '^(build_date|engine_commit|launcher_commit|branch|.*\.sha256)=' }
    $info += "branch=V9", "build_date=$(Get-Date -Format o)", "engine_commit=$commit", "launcher_commit=$commit"
    foreach ($file in 'larp-launcher.exe','bin/larp.exe','bin/larp-znver5.exe') {
        $info += "$file.sha256=$((Get-FileHash $file).Hash.ToLowerInvariant())"
    }
    Set-Content bin\BUILD.txt $info -Encoding ascii
    $sums = Get-ChildItem -File -Recurse -Force | Sort-Object FullName | ForEach-Object {
        $rel = $_.FullName.Substring($pkg.Length + 1).Replace('\','/')
        if ($rel -ne 'bin/SHA256SUMS.txt') { "$((Get-FileHash -LiteralPath $_.FullName).Hash.ToLowerInvariant())  $rel" }
    }
    Set-Content bin\SHA256SUMS.txt $sums -Encoding ascii
} finally { Pop-Location }
$name = 'LarpMoreBetter-0.8.1-PR444-openNR-Auto-FP8-FP16-ResetTrace-V9-Win64'
$zip = "$out\$name.zip"
tar.exe -a -cf $zip -C $out $folder
Assert-BuildExit
tar.exe -tf $zip | Select-String 'exe$|BUILD.txt|SHA256SUMS.txt|nvngx_dlssnr.dll'
Assert-BuildExit
Copy-Item "$root\FEATURES.md" "$out\$name.md"
"$((Get-FileHash $zip).Hash.ToLowerInvariant())  $name.zip" | Set-Content "$zip.sha256" -Encoding ascii
Get-ChildItem "$out\$name.*"
```

成品保存在 `$out`。重新编译后哈希会变化，请保留原始 ZIP 供下次构建使用。启动前请自行准备合法取得的游戏文件。

### openNR 模型选择

在启动器中选择 **Auto**，RTX 50 系使用官方签名 FP8 模型，RTX 20、30、40 系使用指定 SHA-256 的社区 FP16 模型。请将两类模型分开放置，重启游戏后再确认实际加载结果。

## 反馈与来源

反馈问题时请注明分支、显卡、驱动、分辨率、帧生成方式及复现步骤。分享日志前请移除个人路径和账号信息。

本分支基于 [LarpMoreBetter](https://github.com/larp-more-better/larp-more-better) 的 `82a3657`，包含 PR #444 和 openNR 相关改动。项目由 X-Minc 独立维护。许可证和第三方归属详见 [LICENSE](LICENSE) 与 [CREDITS.md](CREDITS.md)。
