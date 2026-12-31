# 从源码构建 LMB-Minc 1.1.0 Hotfix · MapPad

[英文版](BUILD.md) · [使用指南](README.zh-CN.md)

需要 Windows x64、Git、Rustup、Node.js 20+、MSVC x64 和 Windows SDK（含 `dxc.exe`、`rc.exe`）。打包脚本直接使用 Node.js 内置模块，无需执行 `npm install`。

<details>
<summary>检查并安装 Windows 开发工具</summary>

运行以下 PowerShell 脚本检查开发工具。默认仅检查。若有工具缺失，将 `$installMissing` 设为 `$true` 后重新运行。安装后请重新打开 PowerShell。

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

已有 Visual Studio 时，可通过 Visual Studio Installer 添加 MSVC x64 和 Windows SDK。脚本检查的是默认 SDK 路径。如果安装在其他位置，请在开发人员命令行中执行 `Get-Command dxc.exe,rc.exe`。缺少 clang-cl 时，引擎会使用 Rust Opus 解码器。如需原生 Opus，可执行 `winget install -e --id LLVM.LLVM --no-upgrade`。

</details>

### 获取源码

以下命令检出本次发布的源码标签。

```powershell
git clone --single-branch --branch v1.1.0-hotfix-map-pad https://github.com/X-Minc/LMB-Minc.git LMB-Minc
Set-Location LMB-Minc
```

只需要编译引擎和启动器时，执行 `node packaging/minc/build.cjs --build-only`，产物位于 `target/programs/<version>/`。制作完整便携包请继续以下步骤。

### 准备运行库和模型

打包脚本按[运行库清单](https://github.com/X-Minc/LMB-Minc/blob/v1.1.0-hotfix-map-pad/packaging/minc/runtime.json)校验文件。请自行准备有权使用的两份模型，放入以下位置。脚本不会下载模型。

```text
target/runtime-input/
└── bin/
    ├── dlssnr/fp8/nvngx_dlssnr.dll
    └── dlss-nr-compat/nvngx_dlssnr.dll
```

启动器的 **自动**模式为 RTX 50 系列选择 FP8 模型，为 RTX 20、30、40 系列选择社区 FP16 模型。重启游戏后可通过诊断日志确认实际加载的后端。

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

第一条命令仅准备并校验运行库。第二条命令会再次校验，编译 x86-64-v3 和 Zen 5 两套引擎及图形启动器，生成 ZIP 并解压复核。发布包、中英文 README、更新记录、构建指南、特性说明和 SHA-256 校验文件位于 `target/dist/<version>/` 下本次构建的子目录。

- `--no-upstream` 禁止自动下载上游发布包。
- `--offline` 禁止下载运行库，并使用 Cargo 的 `--frozen` 模式。请提前准备工具链、依赖缓存和运行库。

发布前请核对构建记录中的 Git 提交及工作区改动，并确认第三方文件的分发授权。请勿将运行库或模型提交到源码仓库。
