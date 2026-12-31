# Building LMB-Minc 1.1.0 Hotfix · MapPad

[Chinese edition](BUILD.zh-CN.md) · [User guide](README.md)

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

Check out the tag for this release.

```powershell
git clone --single-branch --branch v1.1.0-hotfix-map-pad https://github.com/X-Minc/LMB-Minc.git LMB-Minc
Set-Location LMB-Minc
```

To compile only the engines and launcher, run `node packaging/minc/build.cjs --build-only`. Outputs go under `target/programs/<version>/`. For a complete portable ZIP, continue below.

## Prepare runtime files and models

The builder verifies files against the [runtime manifest](https://github.com/X-Minc/LMB-Minc/blob/v1.1.0-hotfix-map-pad/packaging/minc/runtime.json). Supply both models under licenses that allow your use. The builder does not download them.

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

The first command prepares and verifies runtime files. The second verifies again, builds the x86-64-v3 and Zen 5 engines and the launcher, creates the ZIP and checks every extracted file. Find the archive, both READMEs, the changelog, the build guide, feature notes and SHA-256 checksum in the new subdirectory under `target/dist/<version>/`.

- `--no-upstream` prevents automatic downloads of the upstream release.
- `--offline` disables runtime downloads and uses Cargo's `--frozen` mode. Prepare the toolchain, dependency cache and runtime files first.

Before publishing, check the commit IDs, local changes and redistribution rights for third-party files. Keep runtime libraries and models out of the source repository.
