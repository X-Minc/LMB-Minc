# Building LMB-Minc 1.2.0

[简体中文](#源码构建) · [User guide](README.md)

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

## Get the source

Use the release tag for the original 1.2.0 source. To package the latest documentation, run the build from the checkout containing this guide instead.

```powershell
git clone --single-branch --branch v1.2.0 https://github.com/X-Minc/LMB-Minc.git LMB-Minc-1.2.0
Set-Location LMB-Minc-1.2.0
```

To compile only the engines and launcher, run `node packaging/minc/build.cjs --build-only`. Outputs go under `target/programs/1.2.0/`. For a complete portable ZIP, continue below.

## Prepare runtime files and models

The builder verifies files against the [runtime manifest](https://github.com/X-Minc/LMB-Minc/blob/v1.2.0/packaging/minc/runtime.json). Supply both models under licenses that allow your use. The builder does not download them.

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

## Verify and package

```powershell
node packaging/minc/build.cjs --prepare
node packaging/minc/build.cjs
```

The first command prepares and verifies runtime files. The second verifies again, builds the x86-64-v3 and Zen 5 engines and the launcher, creates the ZIP and checks every extracted file. Find the archive, both READMEs, the changelog, the build guide, feature notes and SHA-256 checksum in the new subdirectory under `target/dist/1.2.0/`.

- `--no-upstream` prevents automatic downloads of the upstream release.
- `--offline` disables runtime downloads and uses Cargo's `--frozen` mode. Prepare the toolchain, dependency cache and runtime files first.

Before publishing, check the commit IDs, local changes and redistribution rights for third-party files. Keep runtime libraries and models out of the source repository.

## 源码构建

需要 Windows x64、Git、Rustup、Node.js 20+、MSVC x64 和 Windows SDK（含 `dxc.exe`、`rc.exe`）。打包脚本直接使用 Node.js 内置模块，无需执行 `npm install`。

环境检查脚本见本页上方的 Windows 开发工具检查。默认仅检查。如需安装缺失的工具，将 `$installMissing` 设为 `$true` 后再次运行，并重新打开 PowerShell。

### 获取源码

以下命令检出 1.2.0 发布时的源码。要包含更新后的文档，请直接在含本指南的源码目录中构建。

```powershell
git clone --single-branch --branch v1.2.0 https://github.com/X-Minc/LMB-Minc.git LMB-Minc-1.2.0
Set-Location LMB-Minc-1.2.0
```

只需要编译引擎和启动器时，执行 `node packaging/minc/build.cjs --build-only`，产物位于 `target/programs/1.2.0/`。制作完整便携包请继续以下步骤。

### 准备运行库和模型

打包脚本按[运行库清单](https://github.com/X-Minc/LMB-Minc/blob/v1.2.0/packaging/minc/runtime.json)校验文件。请自行准备有权使用的两份模型，放入以下位置。脚本不会下载模型。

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

第一条命令仅准备并校验运行库。第二条命令会再次校验，编译 x86-64-v3 和 Zen 5 两套引擎及图形启动器，生成 ZIP 并解压复核。发布包、中英文 README、更新记录、构建指南、特性说明和 SHA-256 校验文件位于 `target/dist/1.2.0/` 下本次构建的子目录。

- `--no-upstream` 禁止自动下载上游发布包。
- `--offline` 禁止下载运行库，并使用 Cargo 的 `--frozen` 模式。请提前准备工具链、依赖缓存和运行库。

发布前请核对构建记录中的 Git 提交及工作区改动，并确认第三方文件的分发授权。请勿将运行库或模型提交到源码仓库。
