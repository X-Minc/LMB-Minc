# LMB-Minc 1.1.0-rc1 / 资源调度与光效控制

1.1.0-rc1 新增 Tools → Lighting、Beer RR 设置恢复、资源等待索引、上传余量索引、25–250 微秒自适应轮询与 low1_fps。使用方法见 README.md。默认开启两项队列优化，并保留 V9 的诊断格式。

- 根据提交涉及的资源决定复制队列等待范围。无法确定依赖时保留完整等待。
- 队列等待内存值时先短暂轮询，再休眠。轮询可能增加 CPU 占用。
- 上传缓冲区优先利用剩余空间，光追加速结构资源表使用哈希集合去重。
- 切换渲染分辨率后，在常规清理周期内最多复查三次显存压力，仅回收空闲资源。
- 所有显存容量默认启用 WDDM 驻留优先级管理。实际表现取决于驱动、场景和显存压力。

在 `lmb.toml` 的 `[overrides]` 中，将 `LARP_PRECISE_COPY_WAIT`、`LARP_FAST_VALUE_WATCH` 或 `LARP_RESIDENCY_PRIORITY` 单独设为 `"0"` 并重启，可关闭对应优化。恢复为 `"1"` 可重新开启。测试时建议固定画质、路线和时间段，分别比较基础帧率与帧时间。

首次安装默认关闭性能悬浮窗及详细诊断。已有配置可在 Tools → Performance diagnostics 中选择 Disable all，悬浮窗另行设置为 Off。

可选 Frame Warp UAV 交换链测试曾在一台 RTX 5060 上返回 `DXGI_ERROR_INVALID_CALL`。两项队列开关均关闭时也能复现。尚未确认此问题对实际游戏的影响。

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
