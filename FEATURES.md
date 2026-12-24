# LMB-Minc V4 / 自适应显存管理

依据 DXGI 实时预算和共享内存变化分级回收空闲资源，使用连续采样和冷却时间减少反复回收。

在 Graphics → Adaptive VRAM 选择 Auto、Conservative、Balanced、Performance 或 Off，重启游戏生效。Auto 随预算选用 85%、88% 或 92% 的触发阈值。

Off 关闭本版新增策略，保留原有显存管理。阈值按预算计算，不是物理显存容量。
