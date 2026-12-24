# LMB-Minc V3 / 跨上下文复用 DLSS SR 实例

切档后最多暂存一个普通 SR 实例。两秒内满足尺寸、预设、曝光、GPU 完成状态和独占引用等条件时可复用，并重置时间历史。

搜索 `DLSS SR context transfer` 查看复用结果。设置 `LARP_DLSS_SR_REUSE=0` 可禁用。

RR、DLAA 和不兼容实例不参与复用。复用可能保留较大尺寸的内部分配，显存不一定下降。
