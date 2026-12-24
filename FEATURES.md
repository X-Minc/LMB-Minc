# LMB-Minc V9 / DLSS 切档诊断

DLSS SR 或 RR 切换渲染比例后，记录切换前最多 30 帧和切换后 120 帧。每次切换单独编号，默认启用 GPU 队列计时。

保持同一场景，依次选择 Quality → Balanced → Quality，每档至少等 120 个原生帧。搜索 `V9 reset sample`，用 `id` 区分切换，负 `offset` 表示切换前。`memory_mib` 依次为本地用量、预算和共享用量。

诊断可能增加开销，尚未确认持续掉帧的根因。`present_us` 记录 Present 调用，`xefg_markers_us` 只记录 CPU 标记。设置 `LARP_RESET_TRACE=0` 可关闭自动诊断，显式 `LARP_CARD_TIMES` 设置优先。
