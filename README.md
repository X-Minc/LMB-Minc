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

## 从源码构建

准备 Git、Rustup、MSVC C++ 构建工具及 Windows SDK。项目通过 [rust-toolchain.toml](rust-toolchain.toml) 指定 Rust 工具链。

```powershell
git clone --branch V9 --single-branch https://github.com/X-Minc/LMB-Minc.git
cd LMB-Minc
cargo build --locked --release -p larp --target x86_64-pc-windows-msvc
cd launcher
cargo build --locked --release -p larp-launcher --bin larp-launcher
```

这两条构建命令分别生成引擎和图形启动器。运行还需要匹配的运行库及自行合法取得的游戏文件。仓库不分发游戏内容、专有模型 DLL 或整合安装包。

### openNR 模型选择

在启动器中选择 **Auto**，RTX 50 系使用官方签名 FP8 模型，RTX 20、30、40 系使用指定 SHA-256 的社区 FP16 模型。请将两类模型分开放置，重启游戏后再确认实际加载结果。

## 反馈与来源

反馈问题时请注明分支、显卡、驱动、分辨率、帧生成方式及复现步骤。分享日志前请移除个人路径和账号信息。

本分支基于 [LarpMoreBetter](https://github.com/larp-more-better/larp-more-better) 的 `82a3657`，包含 PR #444 和 openNR 相关改动。项目由 X-Minc 独立维护。许可证和第三方归属详见 [LICENSE](LICENSE) 与 [CREDITS.md](CREDITS.md)。
