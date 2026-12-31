//! Simplified Chinese presentation for the overlay. Never translate persisted keys or values.
use std::borrow::Cow;

pub(super) fn label(s: &str) -> &str {
    match s {
        "(clamped)" => "（已限制）",
        "1 level down" => "降 1 级",
        "1 setting needs a game restart to apply" => "1 项设置需重启游戏生效",
        "1% LOW" => "1% 低帧",
        "100% is the game's standard strength." => "100% 为游戏原始强度。",
        "100% keeps its original size." => "100% 保留原始大小。",
        "16x Anisotropic Filtering" => "16 倍各向异性过滤",
        "2 levels down" => "降 2 级",
        "200 nits is reference; adjust live to match room lighting." => {
            "参考值为 200 尼特，可随环境光实时调整。"
        }
        "3x and higher need the MFG Unlocker enabled and Frame Warp off on RTX 40" => {
            "RTX 40 使用 3 倍及以上时需启用多帧生成解锁器并关闭帧变形。"
        }
        "A cap keeps motion steady and fans quieter." => "限制帧率有助于稳定画面并降低风扇噪声。",
        "Achievements" => "成就",
        "Adds a little input delay, so it works best above 60 FPS." => {
            "会增加少量输入延迟，建议基础帧率超过 60 FPS。"
        }
        "Adds extra frames between real ones so motion looks smoother." => {
            "在真实帧间插入额外画面，使动作更流畅。"
        }
        "Adds fine noise to reduce bands in HDR gradients." => "添加细微噪点以减少 HDR 渐变色带。",
        "Adds geometry to tree trunks and branches." => "增加树干和树枝的几何细节。",
        "Adds trigger resistance and effects on a DualSense." => {
            "为 DualSense 添加扳机阻力和特效。"
        }
        "Adjusts how bright colors fade toward white." => "调整亮色向白色过渡的程度。",
        "Adjusts how closely bright colors keep their hue." => "调整亮色保留原始色相的程度。",
        "Adjusts how strongly the game's color grade is applied." => "调整游戏调色效果的强度。",
        "Adjusts saturation compensation in the HDR grade." => "调整 HDR 调色中的饱和度补偿。",
        "Adjusts the overall brightness of the HDR scene." => "调整 HDR 场景的整体亮度。",
        "Adjusts where the tone mapper clips bright whites." => "调整色调映射裁切亮白色的阈值。",
        "Advanced" => "高级",
        "Aim & speed vignette" => "瞄准与高速移动暗角",
        "All achievements unlocked!" => "已解锁全部成就！",
        "All" => "全部",
        "Also off when Vignette is off. Next start." => "关闭暗角也会禁用此项，下次启动生效。",
        "Ambient lighting quality" => "环境光质量",
        "Applied live" => "已即时应用",
        "Applied live. Try LSFG instead for steadier FPS." => {
            "已即时应用。建议改用小黄鸭（LSFG）插帧，帧率可能更稳。"
        }
        "Saved for the next frame reset. Try LSFG instead for steadier FPS." => {
            "已保存，下次画面重置生效。建议改用小黄鸭（LSFG）插帧，帧率可能更稳。"
        }
        "Saved. Restart the game to apply. Try LSFG instead for steadier FPS." => {
            "已保存，重启游戏生效。建议改用小黄鸭（LSFG）插帧，帧率可能更稳。"
        }
        "For steadier FPS, try Lossless Scaling (LSFG)." => "实测小黄鸭（LSFG）插帧时帧率更稳，建议试用。",
        "Turn off built-in frame generation before using LSFG." => "使用小黄鸭插帧前，请先关闭内置帧生成。",
        "Applies at the next frame reset." => "下次画面重置时生效。",
        "Applies live while HDR grading is active." => "启用 HDR 调色时即时生效。",
        "Applies on foot and while driving." => "步行和驾驶时均生效。",
        "Applies to heat shimmer around vehicles and scenery." => "影响车辆和景物周围的热浪。",
        "Asynchronous compute" => "异步计算",
        "Auto (1.5 s)" => "自动（1.5 秒）",
        "Auto (VRR) caps just under a variable refresh range." => {
            "自动模式将帧率限制在可变刷新率上限略下方。"
        }
        "Auto (VRR)" => "自动（VRR）",
        "Auto HDR" => "自动 HDR",
        "Auto chooses a backend for your upscaler and hardware." => {
            "根据超分辨率技术和硬件自动选择后端。"
        }
        "Auto chooses a preset based on the DLSS quality mode." => {
            "自动模式根据 DLSS 质量档位选择模型。"
        }
        "Auto follows Upscale Quality." => "自动模式跟随超分辨率质量。",
        "Auto follows the controller or keyboard you used last." => {
            "自动跟随最近使用的手柄或键盘。"
        }
        "Auto waits 1.5 s after you move the mouse." => "自动模式会在移动鼠标后等待 1.5 秒。",
        "Auto" => "自动",
        "Auto-Fix undone" => "已撤销自动修复",
        "Auto-Fix" => "自动修复",
        "Background FPS" => "后台帧率",
        "Balanced" => "均衡",
        "Beer RR (Raw Reflections)" => "Beer RR（原始反射）",
        "Beer RR on: DLSS + Ray Reconstruction (restart to apply)" => {
            "已开启 Beer RR、DLSS 和光线重建，重启生效"
        }
        "Boost goes a bit further at the cost of a little more power." => {
            "增强模式可进一步降低延迟，但会略微增加功耗。"
        }
        "Boot Hint" => "启动提示",
        "Borderless" => "无边框",
        "Bottom Center" => "底部居中",
        "Bottom Left" => "左下角",
        "Bottom Right" => "右下角",
        "Brightens or darkens the finished picture." => "调亮或调暗最终画面。",
        "Brighter highlights and richer colour on an HDR screen." => {
            "在 HDR 屏幕上呈现更亮的高光和更丰富的色彩。"
        }
        "Brightness of dark areas; 15 is the game's default." => "调整暗部亮度，游戏默认值为 15。",
        "Bronze" => "青铜",
        "Btm Ctr" => "底部居中",
        "Btm Right" => "右下角",
        "Bug Bundle (Ctrl+F12)" => "诊断包（Ctrl+F12）",
        "Button Prompts" => "按键提示",
        "COMPILING PIPELINES" => "正在编译管线",
        "Camera data sent to DLSS Frame Generation." => "发送给 DLSS 帧生成的相机数据。",
        "Caps how many frames the game draws each second." => "限制游戏每秒渲染的帧数。",
        "Caps textures and pools at a share of the GPU's memory." => {
            "按显存比例限制纹理和资源池用量。"
        }
        "Capturing bug bundle..." => "正在收集诊断信息…",
        "Centered keeps the original placement." => "居中模式保留原位。",
        "Change" => "更改",
        "Changes apply immediately." => "更改立即生效。",
        "Changes apply live without restarting the game." => "即时生效，无需重启游戏。",
        "Changes apply straight away." => "更改立即生效。",
        "Changes brightness in the darkest parts of the scene." => "调整场景最暗区域的亮度。",
        "Changes brightness in the lightest parts of the scene." => "调整场景最亮区域的亮度。",
        "Changes color intensity in bright highlights." => "调整高光区域的色彩浓度。",
        "Changes how much the edges of the picture darken." => "调整画面边缘变暗的程度。",
        "Changes overall color intensity in the HDR scene." => "调整 HDR 场景整体色彩浓度。",
        "Changes the difference between light and dark tones." => "调整亮部和暗部的差异。",
        "Changes the size of the radar at the bottom left." => "调整左下角雷达大小。",
        "Chapters 1-3 are naturally dry. Applies live." => "前三章本就少雨。即时生效。",
        "Chapters 1-3 are naturally dry. Takes effect next start." => {
            "前三章本就少雨。下次启动生效。"
        }
        "Choose a backend here and restart to apply it." => "选择后端后重启游戏生效。",
        "Choose the modern bar or the v0.6.3 frosted glass HUD." => {
            "选择现代信息栏或 0.6.3 版磨砂玻璃浮窗。"
        }
        "Chooses how the game window fills the screen." => "选择游戏窗口在屏幕上的显示方式。",
        "Chooses the DLSS Ray Reconstruction model." => "选择 DLSS 光线重建模型。",
        "Chooses the color model used for hue correction." => "选择用于色相校正的颜色模型。",
        "Chooses the filter that sharpens the upscaled image." => {
            "选择超分辨率画面使用的锐化滤镜。"
        }
        "Chooses the gamma correction applied to the grade." => "选择调色时使用的伽马校正。",
        "Chooses which button icons the game shows." => "选择游戏显示的按键图标。",
        "Classic (v0.6.3)" => "经典 (v0.6.3)",
        "Classic shows feature chips and an expanded frametime graph." => {
            "经典模式显示功能标签和展开的帧时间图。"
        }
        "Classic" => "经典",
        "Close" => "关闭",
        "Compact" => "精简",
        "Continue playing to unlock this secret achievement." => "继续游戏以解锁这项隐藏成就。",
        "Controller Menu Chord" => "手柄菜单组合键",
        "Controls how much fast movement blurs." => "调整快速移动时的模糊程度。",
        "Controls midtone and non-peak brightness in HDR." => "调整 HDR 中间调和非峰值亮度。",
        "Controls" => "控制",
        "Couldn't export the preset" => "预设导出失败",
        "Couldn't save the bug bundle" => "诊断包保存失败",
        "Crisp" => "清晰",
        "Custom" => "自定义",
        "Cuts the delay between pressing a button and seeing it happen." => {
            "缩短按键到画面响应之间的延迟。"
        }
        "DLSS 5 Intensity" => "DLSS 5 强度",
        "DLSS 5 Model Build" => "DLSS 5 模型精度",
        "DLSS 5 Neural Rendering (Exp.)" => "DLSS 5 神经渲染（实验）",
        "DLSS 5 Skin" => "DLSS 5 皮肤",
        "DLSS 5 Structure" => "DLSS 5 结构",
        "DLSS 5 Tone" => "DLSS 5 色调",
        "DLSS Neural Rendering" => "DLSS 神经渲染",
        "DLSS Preset" => "DLSS 预设",
        "DLSS frame generation requires Reflex" => "DLSS 帧生成需要 Reflex。",
        "DLSS only" => "仅限 DLSS",
        "Damage models" => "损毁模型",
        "Darkens edges when aiming or moving fast." => "瞄准或快速移动时压暗画面边缘。",
        "Decal quality" => "贴花品质",
        "Decoration texture shift" => "装饰纹理降级",
        "Deep surface quality" => "深层地表品质",
        "Default (stock)" => "默认（原版）",
        "Default follows the engine's preset." => "默认使用引擎预设。",
        "Default follows the system language." => "默认跟随系统语言。",
        "Default keeps the stock look; Crisp and Max look sharper." => {
            "默认保留原貌，清晰和最高档会增强锐度。"
        }
        "Default" => "默认",
        "Depth of field" => "景深",
        "Desired frame rate" => "期望帧率",
        "Detail of fog, haze and light shafts." => "雾、薄霭和光束的细节。",
        "Detail of reflections on glass, cars and water." => "玻璃、车辆和水面反射的细节。",
        "Detail of water surfaces and waves." => "水面和波浪的细节。",
        "Detailed" => "详细",
        "Disables frame generation." => "关闭帧生成。",
        "Display & HDR" => "显示与 HDR",
        "Display" => "显示",
        "Draws fewer pixels, then rebuilds a sharp full-size image." => {
            "降低渲染分辨率，再重建清晰的全尺寸画面。"
        }
        "DualSense Adaptive Triggers" => "DualSense 自适应扳机",
        "DualSense Haptics Gain" => "DualSense 触觉增益",
        "DualSense Haptics" => "DualSense 触觉反馈",
        "DualSense Lightbar" => "DualSense 灯条",
        "DualSense PS5 feel" => "DualSense PS5 手感",
        "DualSense Police Radio" => "DualSense 警用电台",
        "DualSense Speaker Gain" => "DualSense 扬声器增益",
        "DualSense Speaker" => "DualSense 扬声器",
        "DualSense Trigger Rumble" => "DualSense 扳机振动",
        "DualSense Trigger Strength" => "DualSense 扳机强度",
        "DualSense map gestures" => "DualSense 地图手势",
        "DualSense pads only. Auto disables it for Xbox controllers." => {
            "仅限 DualSense，自动模式会为 Xbox 手柄关闭。"
        }
        "Enable hardware-accelerated GPU scheduling (HAGS) or turn off frame generation" => {
            "请启用硬件加速 GPU 计划（HAGS）或关闭帧生成。"
        }
        "Enables PC mouse and keyboard input alongside controllers." => "允许同时使用键鼠与手柄。",
        "Enables scene depth-of-field blur." => "开启场景景深模糊。",
        "Enables screen-edge darkening." => "使画面边缘变暗。",
        "Enables the heat distortion effect." => "开启高温空气扭曲效果。",
        "Engine field 0x494; Game default leaves it." => "引擎字段 0x494，选择游戏默认可保留原值。",
        "Engine field 0x49c; Game default leaves it." => "引擎字段 0x49c，选择游戏默认可保留原值。",
        "Engine field 0x4a8; Game default leaves it." => "引擎字段 0x4a8，选择游戏默认可保留原值。",
        "Engine field 0x4ac; Game default leaves it." => "引擎字段 0x4ac，选择游戏默认可保留原值。",
        "Engine field 0x4b4; Game default leaves it." => "引擎字段 0x4b4，选择游戏默认可保留原值。",
        "Engine field 0x4bc; Game default leaves it." => "引擎字段 0x4bc，选择游戏默认可保留原值。",
        "Engine field 0x4c0; Game default leaves it." => "引擎字段 0x4c0，选择游戏默认可保留原值。",
        "Engine field 0x4c8; Game default leaves it." => "引擎字段 0x4c8，选择游戏默认可保留原值。",
        "Engine field 0x4d0; Game default leaves it." => "引擎字段 0x4d0，选择游戏默认可保留原值。",
        "Engine field 0x4d4; Game default leaves it." => "引擎字段 0x4d4，选择游戏默认可保留原值。",
        "Engine field 0x4f0; Game default leaves it." => "引擎字段 0x4f0，选择游戏默认可保留原值。",
        "Engine field 0x4f4; Game default leaves it." => "引擎字段 0x4f4，选择游戏默认可保留原值。",
        "Engine field 0x4f8; Game default leaves it." => "引擎字段 0x4f8，选择游戏默认可保留原值。",
        "Engine field 0x4fc; Game default leaves it." => "引擎字段 0x4fc，选择游戏默认可保留原值。",
        "Engine field 0x500; Game default leaves it." => "引擎字段 0x500，选择游戏默认可保留原值。",
        "Engine field 0x504; Game default leaves it." => "引擎字段 0x504，选择游戏默认可保留原值。",
        "Engine field 0x508; Game default leaves it." => "引擎字段 0x508，选择游戏默认可保留原值。",
        "Engine field 0x50c; Game default leaves it." => "引擎字段 0x50c，选择游戏默认可保留原值。",
        "Engine field 0x514; Game default leaves it." => "引擎字段 0x514，选择游戏默认可保留原值。",
        "Engine field 0x518; Game default leaves it." => "引擎字段 0x518，选择游戏默认可保留原值。",
        "Engine field 0x51c; Game default leaves it." => "引擎字段 0x51c，选择游戏默认可保留原值。",
        "Engine field 0x520; Game default leaves it." => "引擎字段 0x520，选择游戏默认可保留原值。",
        "Engine field 0x528; Game default leaves it." => "引擎字段 0x528，选择游戏默认可保留原值。",
        "Engine field 0x52c; Game default leaves it." => "引擎字段 0x52c，选择游戏默认可保留原值。",
        "Engine field 0x530; Game default leaves it." => "引擎字段 0x530，选择游戏默认可保留原值。",
        "Engine field 0x534; Game default leaves it." => "引擎字段 0x534，选择游戏默认可保留原值。",
        "Engine field 0x538; Game default leaves it." => "引擎字段 0x538，选择游戏默认可保留原值。",
        "Engine field 0x53c; Game default leaves it." => "引擎字段 0x53c，选择游戏默认可保留原值。",
        "Engine field 0x540; Game default leaves it." => "引擎字段 0x540，选择游戏默认可保留原值。",
        "Engine field 0x544; Game default leaves it." => "引擎字段 0x544，选择游戏默认可保留原值。",
        "Engine field 0x548; Game default leaves it." => "引擎字段 0x548，选择游戏默认可保留原值。",
        "Engine field 0x54c; Game default leaves it." => "引擎字段 0x54c，选择游戏默认可保留原值。",
        "Engine field 0x550; Game default leaves it." => "引擎字段 0x550，选择游戏默认可保留原值。",
        "Engine field 0x554; Game default leaves it." => "引擎字段 0x554，选择游戏默认可保留原值。",
        "Engine field 0x558; Game default leaves it." => "引擎字段 0x558，选择游戏默认可保留原值。",
        "Engine field 0x55c; Game default leaves it." => "引擎字段 0x55c，选择游戏默认可保留原值。",
        "Engine field 0x560; Game default leaves it." => "引擎字段 0x560，选择游戏默认可保留原值。",
        "Engine field 0x564; Game default leaves it." => "引擎字段 0x564，选择游戏默认可保留原值。",
        "Engine field 0x568; Game default leaves it." => "引擎字段 0x568，选择游戏默认可保留原值。",
        "Engine field 0x578; Game default leaves it." => "引擎字段 0x578，选择游戏默认可保留原值。",
        "Engine field 0x57c; Game default leaves it." => "引擎字段 0x57c，选择游戏默认可保留原值。",
        "Engine field 0x580; Game default leaves it." => "引擎字段 0x580，选择游戏默认可保留原值。",
        "Engine field 0x584; Game default leaves it." => "引擎字段 0x584，选择游戏默认可保留原值。",
        "Engine field 0x588; Game default leaves it." => "引擎字段 0x588，选择游戏默认可保留原值。",
        "Engine field 0x58c; Game default leaves it." => "引擎字段 0x58c，选择游戏默认可保留原值。",
        "Engine field 0x590; Game default leaves it." => "引擎字段 0x590，选择游戏默认可保留原值。",
        "Engine field 0x591; Game default leaves it." => "引擎字段 0x591，选择游戏默认可保留原值。",
        "Engine field 0x59c; Game default leaves it." => "引擎字段 0x59c，选择游戏默认可保留原值。",
        "Engine field 0x5a0; Game default leaves it." => "引擎字段 0x5a0，选择游戏默认可保留原值。",
        "Engine field 0x5a4; Game default leaves it." => "引擎字段 0x5a4，选择游戏默认可保留原值。",
        "Engine field 0x5a8; Game default leaves it." => "引擎字段 0x5a8，选择游戏默认可保留原值。",
        "Engine field 0x5a9; Game default leaves it." => "引擎字段 0x5a9，选择游戏默认可保留原值。",
        "Engine field 0x5b4; Game default leaves it." => "引擎字段 0x5b4，选择游戏默认可保留原值。",
        "Engine field 0x5b8; Game default leaves it." => "引擎字段 0x5b8，选择游戏默认可保留原值。",
        "Engine field 0x5c4; Game default leaves it." => "引擎字段 0x5c4，选择游戏默认可保留原值。",
        "Engine field 0x5c8; Game default leaves it." => "引擎字段 0x5c8，选择游戏默认可保留原值。",
        "Engine field 0x5d0; Game default leaves it." => "引擎字段 0x5d0，选择游戏默认可保留原值。",
        "Engine field 0x5d4; Game default leaves it." => "引擎字段 0x5d4，选择游戏默认可保留原值。",
        "Engine field 0x5d8; Game default leaves it." => "引擎字段 0x5d8，选择游戏默认可保留原值。",
        "Engine field 0x5dc; Game default leaves it." => "引擎字段 0x5dc，选择游戏默认可保留原值。",
        "Engine field 0x5e0; Game default leaves it." => "引擎字段 0x5e0，选择游戏默认可保留原值。",
        "Engine field 0x5e4; Game default leaves it." => "引擎字段 0x5e4，选择游戏默认可保留原值。",
        "Engine field 0x5e8; Game default leaves it." => "引擎字段 0x5e8，选择游戏默认可保留原值。",
        "Engine field 0x5ec; Game default leaves it." => "引擎字段 0x5ec，选择游戏默认可保留原值。",
        "Engine field 0x5f0; Game default leaves it." => "引擎字段 0x5f0，选择游戏默认可保留原值。",
        "Engine field 0x5f4; Game default leaves it." => "引擎字段 0x5f4，选择游戏默认可保留原值。",
        "Engine field 0x5f8; Game default leaves it." => "引擎字段 0x5f8，选择游戏默认可保留原值。",
        "Engine field 0x604; Game default leaves it." => "引擎字段 0x604，选择游戏默认可保留原值。",
        "Engine field 0x608; Game default leaves it." => "引擎字段 0x608，选择游戏默认可保留原值。",
        "Engine field 0x60c; Game default leaves it." => "引擎字段 0x60c，选择游戏默认可保留原值。",
        "Engine field 0x610; Game default leaves it." => "引擎字段 0x610，选择游戏默认可保留原值。",
        "Engine field 0x614; Game default leaves it." => "引擎字段 0x614，选择游戏默认可保留原值。",
        "Engine field 0x618; Game default leaves it." => "引擎字段 0x618，选择游戏默认可保留原值。",
        "Engine field 0x619; Game default leaves it." => "引擎字段 0x619，选择游戏默认可保留原值。",
        "Engine field 0x61c; Game default leaves it." => "引擎字段 0x61c，选择游戏默认可保留原值。",
        "Engine field 0x620; Game default leaves it." => "引擎字段 0x620，选择游戏默认可保留原值。",
        "Enter" => "回车",
        "Exit Game" => "退出游戏",
        "Exit to Desktop? Press Enter/A again to confirm" => "退出到桌面？再次按 Enter / A 确认",
        "Experimental" => "实验性功能",
        "Experimental: base horizontal first-person view at 16:9." => {
            "实验功能，调整 16:9 下的第一人称水平视野。"
        }
        "Experimental: relights upscaled frames with NVIDIA DLSS 5." => {
            "使用 NVIDIA DLSS 5 对超分辨率画面重新打光。"
        }
        "Experimental: warps the view with late input before display." => {
            "显示前根据最新输入调整视角。"
        }
        "Export Preset" => "导出预设",
        "Exposure (EV)" => "曝光 (EV)",
        "FG Camera Mode" => "帧生成相机模式",
        "FP8 is faster on cards that support it." => "支持 FP8 的显卡使用它时速度更快。",
        "FPS Monitor Style" => "帧率监控样式",
        "Feeds the raw reflection signal into DLSS Ray Reconstruction." => {
            "将原始反射信号交给 DLSS 光线重建。"
        }
        "Fine-tunes how ray-traced lighting is cleaned up each frame." => {
            "调整每帧光追照明的降噪方式。"
        }
        "First-Person Shortcut" => "第一人称快捷键",
        "First-person FOV (Experimental)" => "第一人称视野（实验性）",
        "First-person view" => "第一人称视角",
        "Fixed" => "固定",
        "Fixes seasonal weather while keeping story weather." => "修复季节天气并保留剧情天气。",
        "Flips the scroll direction for weapon and radio wheels." => {
            "反转武器和电台选择轮的滚动方向。"
        }
        "Forced MFG needs a compatible unlocker DLL in bin/mfg and Frame Warp off. Use 2x" => {
            "强制多帧生成需 bin/mfg 中有兼容解锁器并关闭帧变形。建议使用 2 倍。"
        }
        "Frame Generation Backend" => "帧生成后端",
        "Frame Generation" => "帧生成",
        "Frame Pacing" => "帧节奏",
        "Frame Rate Limit" => "帧率上限",
        "Frame Warp requires an NVIDIA RTX GPU. Set latency mode to Off on this GPU" => {
            "帧变形需要 NVIDIA RTX。请在此显卡上关闭延迟模式。"
        }
        "Frame Warp with Frame Gen" => "帧扭曲与帧生成并用",
        "Frame Warp" => "帧变形",
        "Frame cap while the game window is in the background." => "游戏窗口处于后台时的帧率上限。",
        "Frame generation backend is off. Select a backend or turn off the multiplier" => {
            "帧生成后端已关闭。请选择后端或关闭倍率。"
        }
        "Frame generation requires an active upscaler (use DLSS + DLAA, FSR, or XeSS for native resolution)" => {
            "帧生成需要超分辨率。原生分辨率可用 DLSS + DLAA、FSR 或 XeSS。"
        }
        "Frame generation" => "帧生成",
        "Free-roam rain fix" => "自由探索降雨修复",
        "Full keeps the highest texture detail." => "完整档保留最高纹理细节。",
        "Full" => "完整",
        "Fullscreen" => "全屏",
        "Fully takes effect the next time the game starts." => "下次启动游戏时完全生效。",
        "Fur display quality" => "毛发显示品质",
        "Game default" => "游戏默认",
        "Game" => "游戏",
        "Gamma" => "伽马值",
        "Global illumination quality" => "全局光照品质",
        "Gold" => "黄金",
        "Graphics Memory Budget" => "显存预算",
        "Graphics Preset" => "画质预设",
        "Graphics quality preset" => "画质预设",
        "Graphics" => "图形",
        "Graphics: " => "图形设置：",
        "Grass detail distance" => "草地细节距离",
        "Grass shadows" => "草地阴影",
        "HDR Black Floor" => "HDR 黑位",
        "HDR Blowout Restoration" => "HDR 高光色彩恢复",
        "HDR Brightness" => "HDR 亮度",
        "HDR Contrast" => "HDR 对比度",
        "HDR Dither" => "HDR 抖动",
        "HDR Exposure" => "HDR 曝光",
        "HDR Gamma Correction" => "HDR 伽马校正",
        "HDR Grade Hue Correction" => "HDR 调色色相校正",
        "HDR Grade Strength" => "HDR 调色强度",
        "HDR Grade Upgrade (RenoDX)" => "HDR 调色升级（RenoDX）",
        "HDR Highlight Blowout" => "HDR 高光泛白",
        "HDR Highlight Saturation" => "HDR 高光饱和度",
        "HDR Highlights" => "HDR 高光",
        "HDR Hue Correction" => "HDR 色相校正",
        "HDR Hue Processor" => "HDR 色相处理器",
        "HDR Output" => "HDR 输出",
        "HDR Paper White" => "HDR 纸白亮度",
        "HDR Peak Brightness" => "HDR 峰值亮度",
        "HDR Per-Channel Tone Mapping" => "HDR 分通道色调映射",
        "HDR Saturation Correction" => "HDR 饱和度校正",
        "HDR Saturation" => "HDR 饱和度",
        "HDR Shadows" => "HDR 阴影",
        "HDR Tone Mapping" => "HDR 色调映射",
        "HDR Vignette" => "HDR 暗角",
        "HDR White Clip" => "HDR 白色裁切",
        "HUD Placement" => "HUD 位置",
        "HUD Scale" => "HUD 缩放",
        "HUD System Specs" => "HUD 硬件信息",
        "Hair Tile Shadows" => "毛发分块阴影",
        "Hair memory budget" => "毛发显存预算",
        "Hair simulation quality" => "毛发模拟品质",
        "Heat haze" => "热浪扭曲",
        "Height-map shadow quality" => "高度图阴影品质",
        "High" => "高",
        "High-End PC" => "高端电脑",
        "High-detail vehicles" => "高精度载具数",
        "Higher values pick sharper texture levels sooner." => "数值越大，越早使用更清晰的纹理。",
        "How HDR highlights are mapped to your display." => "控制 HDR 高光在屏幕上的映射方式。",
        "How far below your screen's resolution the game is drawn." => {
            "决定实际渲染分辨率与屏幕分辨率的比例。"
        }
        "How far out the game keeps full scenery detail." => "保留完整场景细节的最远距离。",
        "How far the camera turns for each inch of mouse travel." => {
            "鼠标每移动一英寸时镜头转动的幅度。"
        }
        "How much DLSS 5 changes skin rendering." => "调整 DLSS 5 改变皮肤渲染的幅度。",
        "How much DLSS 5 reshapes surface detail." => "调整 DLSS 5 重塑表面细节的幅度。",
        "How much DLSS 5 shifts colour and contrast." => "调整 DLSS 5 改变颜色与对比度的幅度。",
        "How sharp the picture is while Ray Reconstruction runs." => {
            "调整开启光线重建时的画面清晰度。"
        }
        "Imposter quality" => "远景替代体品质",
        "Improves the quality of ray-traced indirect light." => "改善光追间接照明质量。",
        "Install libxess_fg.dll in bin/xess or turn off frame generation" => {
            "请将 libxess_fg.dll 安装到 bin/xess 或关闭帧生成。"
        }
        "Install the DLSS-G DLL (nvngx_dlssg.dll) or turn off frame generation" => {
            "请安装 nvngx_dlssg.dll 或关闭帧生成。"
        }
        "Install the FP16 model in bin/dlssnr/fp16" => "请将 FP16 模型安装到 bin/dlssnr/fp16。",
        "Install the FP8 model in bin/dlssnr/fp8 or select an installed build" => {
            "请将 FP8 模型安装到 bin/dlssnr/fp8 或选择已安装的版本。"
        }
        "Install the Streamline DLLs in bin/streamline or turn off frame generation" => {
            "请将 Streamline DLL 安装到 bin/streamline 或关闭帧生成。"
        }
        "Install the model in bin/dlssnr/fp8 or bin/dlssnr/fp16" => {
            "请将模型安装到 bin/dlssnr/fp8 或 bin/dlssnr/fp16。"
        }
        "Invert Mouse Wheel" => "反转鼠标滚轮",
        "Invert Mouse Y" => "反转鼠标 Y 轴",
        "It hides itself after a few seconds." => "几秒后自动隐藏。",
        "Keep playing or " => "继续游戏或",
        "Keeps Frame Warp on when frame generation is on." => "开启帧生成时保持帧扭曲开启。",
        "Keeps textures sharp at steep viewing angles." => "保持斜视角下的纹理清晰。",
        "Keeps wakes and splashes drawn in the right order." => "确保尾流与水花按正确顺序绘制。",
        "Keyboard & Mouse Preset" => "键鼠预设",
        "Keyboard Driving" => "键盘驾驶",
        "Keyboard" => "键盘",
        "LMB SETTINGS" => "LMB 设置",
        "LOADING PIPELINES" => "正在加载管线",
        "Labs" => "实验",
        "Follow system" => "跟随系统",
        "Language" => "语言",
        "Latency" => "延迟",
        "Legacy RT reflection denoiser bypass." => "旧版光追反射降噪绕过方式。",
        "Lens flare resolution shift" => "镜头光晕分辨率",
        "Lets a pad and mouse and keyboard play at the same time." => {
            "允许同时使用手柄、鼠标和键盘。"
        }
        "Lets multi frame generation run on more cards." => "允许更多显卡使用多帧生成。",
        "Level of Detail Scale" => "细节层级缩放",
        "Light through thin surfaces" => "薄表面透光",
        "Lighting quality" => "光照品质",
        "Lights the controller bar to match the game." => "让手柄灯条随游戏变化。",
        "Lists every field of the game's settings block." => "列出游戏设置块中的所有字段。",
        "Live · NGX" => "即时 · NGX",
        "Live · Streamline" => "即时 · Streamline",
        "Live" => "即时生效",
        "Loads a whole template; any edit makes it Custom." => {
            "加载整套预设，手动修改后标为自定义。"
        }
        "Local Shadow Quality" => "局部阴影质量",
        "Locked by benchmark" => "基准测试锁定",
        "Locked by launch flag" => "启动参数锁定",
        "Locked" => "未解锁",
        "Long shadows" => "长阴影",
        "Longest blur streak the game draws." => "限制画面中最长的模糊拖尾。",
        "Low Spec 8 GB" => "低配（8 GB）",
        "Low" => "低",
        "Lower detail frees video memory and steadies the frame rate." => {
            "降低细节可节省显存并稳定帧率。"
        }
        "MFG Unlocker" => "多帧生成解锁器",
        "MYTHIC" => "神话",
        "Makes the upscaled picture look crisper." => "增强超分辨率画面的锐度。",
        "Manual" => "手动",
        "Map multisampling" => "地图抗锯齿",
        "Match monitor uses the launcher display size." => "匹配显示器时使用启动器指定的显示尺寸。",
        "Match monitor" => "跟随显示器",
        "Match your display so highlights neither clip nor look dull." => {
            "请匹配屏幕峰值亮度，避免高光溢出或发暗。"
        }
        "Max" => "最高",
        "May change focus effects in cutscenes and gameplay." => {
            "可能影响过场动画和游戏中的对焦效果。"
        }
        "Medium" => "中",
        "Memory kept for streaming the world as you move." => "为移动时加载场景预留的内存。",
        "Mirror quality" => "镜面反射品质",
        "Mixed Input" => "混合输入",
        "Modern" => "现代",
        "Motion Blur Limit" => "动态模糊上限",
        "Motion Blur Strength" => "动态模糊强度",
        "Motion Blur" => "动态模糊",
        "Mouse & Keyboard" => "鼠标和键盘",
        "Mouse Sensitivity" => "鼠标灵敏度",
        "Moves the radar to the edges of an ultrawide screen." => "将雷达移到超宽屏边缘。",
        "Moving the mouse forward looks down instead of up." => "向前移动鼠标时向下看。",
        "Multi Frame Gen Unlocker" => "多帧生成解锁器",
        "Mythic" => "神话",
        "NVAPI CPU-Visible VRAM (CVV)" => "NVAPI 显存直写 (CVV)",
        "NVIDIA Reflex" => "NVIDIA Reflex 低延迟",
        "Native" => "原生",
        "Needs DLSS RR" => "需要 DLSS 光线重建",
        "Needs DLSS as the upscaler." => "需要将超分辨率设为 DLSS。",
        "Needs DLSS or RR and a supported driver; falls back if absent." => {
            "需 DLSS 或光线重建及兼容驱动，不满足时自动回退。"
        }
        "Needs RTX 40 or 50. Restart to apply." => "需 RTX 40 或 50 系列，重启生效。",
        "Needs RTX and the Streamline files. Restart to apply." => {
            "需 RTX 显卡和 Streamline 文件，重启生效。"
        }
        "Needs Resizable BAR. Restart to apply." => "需要 Resizable BAR，重启生效。",
        "Needs upscaler" => "需要超分辨率",
        "No Tearing" => "防撕裂",
        "No achievements recorded for this title." => "此游戏暂无成就记录。",
        "No achievements unlocked yet." => "尚未解锁任何成就。",
        "No cap" => "无限制",
        "Off keeps the game's own scaler; DLSS suits NVIDIA." => {
            "关闭后使用游戏原有缩放。NVIDIA 显卡可选 DLSS。"
        }
        "Off keeps the game's own view. Game build 1.0.2.1 only." => {
            "关闭时保留原始视野。仅限游戏版本 1.0.2.1。"
        }
        "Off uses the engine's normal budget." => "关闭时使用引擎默认预算。",
        "Off" => "关",
        "Off: Start and Select act instantly; F10 opens this menu." => {
            "关闭时 Start 和 Select 即时响应，按 F10 打开菜单。"
        }
        "On + Boost" => "开启并增强",
        "On" => "开",
        "On: Start+Select also opens it, with a short wait on each press." => {
            "开启后也可同时按两键打开菜单，单按会略有延迟。"
        }
        "Overall strength of DLSS 5 neural rendering." => "调整 DLSS 5 神经渲染的整体强度。",
        "Overlay & HUD" => "叠加层与 HUD",
        "Overlay Corner" => "浮窗位置",
        "Overlay" => "叠加层",
        "Overridden by [overrides]" => "已由 [overrides] 覆盖",
        "POSITION" => "位置",
        "PREVIEW" => "预览",
        "Parallax occlusion quality" => "视差遮蔽品质",
        "Particle lighting quality" => "粒子光照质量",
        "Particle quality" => "粒子品质",
        "Particle shadows" => "粒子阴影",
        "People props texture limit" => "行人配饰纹理",
        "People texture limit" => "行人纹理上限",
        "Perf HUD: " => "性能浮窗：",
        "Performance Overlay" => "性能浮窗",
        "Performance gives the most frames; Native keeps every pixel." => {
            "性能模式优先帧率，原生模式保留全部像素。"
        }
        "Performance" => "性能",
        "Picks which NVIDIA image model cleans up the picture." => "选择 NVIDIA 图像重建模型。",
        "Plays game audio through the DualSense haptic motors." => {
            "将游戏音频转换为 DualSense 马达振动。"
        }
        "Plays game sounds from the controller speaker." => "通过手柄扬声器播放游戏声音。",
        "Plays police scanner chatter on the controller." => "通过手柄播放警用电台通话。",
        "Preset J" => "预设 J",
        "Preset K" => "预设 K",
        "Preset L" => "预设 L",
        "Preset M" => "预设 M",
        "Press F9 to cycle it at any time." => "随时按 F9 循环切换。",
        "Projection (Default)" => "投影（默认）",
        "Projection avoids pan ghosting; Synced (GPU) uses" => {
            "投影模式减少平移重影，同步模式（GPU）"
        }
        "Quality" => "画质",
        "RR Ray Tracing Blend" => "RR 光追混合",
        "Raises the darkest black level in the HDR scene." => "抬高 HDR 场景最暗的黑色亮度。",
        "Raw Engine Tweaks" => "引擎底层调整",
        "Raw" => "原始",
        "Ray Reconstruction Mode" => "光线重建模式",
        "Ray Reconstruction Preset" => "光线重建预设",
        "Ray Reconstruction" => "光线重建",
        "Ray Tracing Quality" => "光线追踪质量",
        "Ray-traced distant lights" => "光追远景灯光",
        "Ray-traced local shadows" => "光追局部阴影",
        "Ray-traced moving shadows" => "光追动态阴影",
        "Ray-traced sun shadows" => "光追太阳阴影",
        "Ray-tracing structure quality" => "光追结构品质",
        "Real (CPU)" => "真实（CPU）",
        "Real uses legacy CPU camera." => "真实模式使用旧版 CPU 相机。",
        "Reduce Motion" => "减少动态效果",
        "Reduces hue shifts from the game's color grade." => "减少游戏调色带来的色相偏移。",
        "Reflection Quality" => "反射质量",
        "Reflex 2 Frame Warp (Exp.)" => "Reflex 2 帧扭曲（实验）",
        "Reflex requires an NVIDIA GPU. Set latency mode to Off" => {
            "Reflex 需要 NVIDIA 显卡，请关闭延迟模式。"
        }
        "Refreshes the game waits for between frames." => "两帧之间等待的刷新次数。",
        "Requires DLSS Ray Reconstruction and a restart." => "需要开启 DLSS 光线重建并重启游戏。",
        "Resets frame" => "重置画面",
        "Resistance of the adaptive triggers." => "调整自适应扳机阻力。",
        "Resolution of shadows cast by the sun and moon." => "太阳和月亮投射的阴影分辨率。",
        "Resolution of shadows from lamps and headlights." => "灯具和车灯投射的阴影分辨率。",
        "Resolution" => "分辨率",
        "Restart later" => "稍后重启",
        "Restart needed" => "需重启",
        "Restart required" => "需要重启",
        "Restart to apply." => "重启后生效。",
        "Restart" => "重新启动",
        "Restores color in bright areas during tone mapping." => "在色调映射时恢复高亮区域的颜色。",
        "Restores falling free-roam rain outside missions." => "恢复任务外自由探索时的降雨。",
        "Runs NVIDIA DLSS frame generation directly, up to 2×." => {
            "直接运行 NVIDIA DLSS 帧生成，最高 2 倍。"
        }
        "SECRETS" => "隐藏成就",
        "SOUND" => "声音",
        "Save Bug Bundle (Ctrl+F12)" => "保存诊断包（Ctrl+F12）",
        "Saved 1" => "已保存 1",
        "Saved 2" => "已保存 2",
        "Saved 3" => "已保存 3",
        "Saved 4" => "已保存 4",
        "Saved to controls.ini and applied live." => "保存到 controls.ini 并即时生效。",
        "Saved — applies at the next frame reset" => "已保存，下次画面重置时生效",
        "Saved — restart the game to start Streamline Frame Generation" => {
            "已保存，重启游戏后启用 Streamline 帧生成"
        }
        "Saved — restart to apply" => "已保存，重启生效",
        "Scales HDR brightness below the peak." => "调整 HDR 峰值以下的亮度。",
        "Scales how soon distant models switch detail." => "控制远处模型切换细节层级的距离。",
        "Scales motion blur shutter length when Motion Blur is on." => {
            "开启动态模糊时调整快门时长。"
        }
        "Screen-space samples" => "屏幕空间采样",
        "Seasonal weather fix" => "季节天气修复",
        "Secret Achievement" => "隐藏成就",
        "See-through shadow quality" => "半透明阴影品质",
        "Select DLSS upscaling or turn off Ray Reconstruction" => {
            "请选择 DLSS 超分辨率或关闭光线重建。"
        }
        "Select DLSS upscaling to enable DLSS 5 NR" => {
            "请将超分辨率设为 DLSS 以启用 DLSS 5 神经渲染。"
        }
        "Select FSR or XeSS. DLSS requires an NVIDIA RTX GPU" => {
            "DLSS 需要 NVIDIA RTX，请选择 FSR 或 XeSS。"
        }
        "Select a different backend. Native NGX frame generation requires RTX 40 or 50" => {
            "原生 NGX 帧生成需要 RTX 40/50，请更换后端。"
        }
        "Select a frame generator supported by your GPU. This backend requires an NVIDIA RTX GPU" => {
            "此后端需要 NVIDIA RTX，请改用显卡支持的帧生成技术。"
        }
        "Select an HDR-capable display or turn off HDR" => "请选择支持 HDR 的显示器或关闭 HDR。",
        "Selects the keyboard and mouse layout." => "选择键鼠布局。",
        "Self-shadowing on character hair." => "角色毛发的自阴影。",
        "Set the frame generation multiplier to Off or allow Frame Warp with FG" => {
            "请关闭帧生成倍率，或允许帧变形与帧生成并用。"
        }
        "Sets the language for the menu and performance HUD." => "设置菜单和性能浮窗的语言。",
        "Sets the title display size at startup." => "设置游戏启动时的显示分辨率。",
        "Sets where the FPS monitor sits on screen." => "设置帧率监控在屏幕上的位置。",
        "Shader Compile Toast" => "着色器编译提示",
        "Sharpening Mode" => "锐化模式",
        "Sharpening strength (adv.)" => "锐化强度 (高级)",
        "Sharpening" => "锐化强度",
        "Shows CPU and GPU names in the expanded HUD." => "在展开的浮窗中显示 CPU 和 GPU 名称。",
        "Shows a short reminder of the menu keys when the game starts." => {
            "启动游戏时短暂显示菜单快捷键。"
        }
        "Shows frame rate and frame time on screen while you play." => "在游戏中显示帧率和帧时间。",
        "Shows the compiling-shaders status during gameplay." => "游戏中显示着色器编译状态。",
        "Silver" => "白银",
        "Simple / Advanced" => "模式",
        "Simple" => "简洁",
        "Skodar runs DLSS frame generation through NVIDIA Streamline." => {
            "Skodar 通过 NVIDIA Streamline 运行 DLSS 帧生成。"
        }
        "Small object cull size" => "小物体剔除阈值",
        "Soft Shadows" => "柔和阴影",
        "Softness of shadow edges; Default keeps the title's." => {
            "调整阴影边缘柔和度，默认保留原貌。"
        }
        "Square / X + D-Pad Down" => "方块 / X + 方向键下",
        "Steam Right Grip" => "Steam 右握把",
        "Stock" => "原版",
        "Streaming Budget" => "流送预算",
        "Streamline on RTX 20/30 requires the external MFG Unlocker in bin/mfg, enabled with Frame Warp off" => {
            "RTX 20/30 使用 Streamline 时需启用 bin/mfg 中的解锁器并关闭帧变形。"
        }
        "Strength of DualSense haptic feedback." => "调整 DualSense 触觉反馈强度。",
        "Subsurface scattering" => "次表面散射",
        "Sun Shadow Quality" => "日光阴影质量",
        "Sun screen-space shadows" => "太阳屏幕阴影",
        "Swipe to pan and pinch to zoom on the map." => "滑动平移地图，双指捏合缩放。",
        "Switches between first and third person on a controller." => {
            "用手柄切换第一人称和第三人称。"
        }
        "Switches the title camera. F7 also toggles it." => "切换游戏视角，也可按 F7。",
        "Sync Interval" => "同步间隔",
        "Synced (GPU)" => "同步（GPU）",
        "Synchronizes presentation to display refresh." => "让画面呈现与显示器刷新同步。",
        "TOASTS" => "通知",
        "Tabs" => "翻页",
        "Takes effect the next time the game starts." => "下次启动游戏生效。",
        "Tells the game how bright your screen can get." => "设置显示器可达到的最高亮度。",
        "Temporal Anti-Aliasing" => "时间抗锯齿",
        "Tessellation" => "曲面细分",
        "Test Toast" => "测试通知",
        "Texture Detail" => "纹理细节",
        "Texture LOD Bias" => "纹理 LOD 偏移",
        "Texture distance, HD models" => "纹理距离 (高清)",
        "Texture distance, all" => "纹理距离 (全部)",
        "Texture distance, buildings" => "纹理距离 (建筑)",
        "Texture distance, distant" => "纹理距离 (远景)",
        "Texture distance, far 1" => "纹理距离 (超远 1)",
        "Texture distance, far 2" => "纹理距离 (超远 2)",
        "Texture distance, far 3" => "纹理距离 (超远 3)",
        "Texture distance, far 4" => "纹理距离 (超远 4)",
        "Texture distance, high mat." => "纹理距离 (高材质)",
        "Texture distance, lone HD" => "纹理距离 (独立高清)",
        "Texture distance, low mat." => "纹理距离 (低材质)",
        "Texture distance, medium mat." => "纹理距离 (中材质)",
        "Texture distance, objects" => "纹理距离 (物体)",
        "Texture level bias" => "纹理层级偏移",
        "Texture quality" => "纹理品质",
        "Texture streaming quality" => "纹理流式加载",
        "Texture upgrades a frame" => "每帧纹理升级数",
        "The game's own TAA; upscalers replace it." => "游戏自带 TAA，开启超分辨率后会被替代。",
        "The game's own render scale before upscaling." => "超分辨率处理前的游戏内部渲染比例。",
        "This backend supports up to 2x" => "此后端最高支持 2 倍。",
        "Time-of-day quality" => "昼夜效果品质",
        "Tinted see-through shadows" => "半透明染色阴影",
        "Title Render Scale" => "游戏渲染比例",
        "Tone-maps each color channel separately when enabled." => "分别处理各颜色通道的色调映射。",
        "Too much can make edges look harsh." => "过高会使边缘生硬。",
        "Top Center" => "顶部居中",
        "Top Ctr" => "顶部居中",
        "Top Left" => "左上角",
        "Top Right" => "右上角",
        "Touchpad clicks keep their normal controls." => "触控板按压保持原有功能。",
        "Tracks offline achievements and shows the Achievements tab." => {
            "跟踪离线成就并显示成就页。"
        }
        "Transfer queues" => "传输队列",
        "Tree Tessellation" => "树木曲面细分",
        "Tree quality" => "树木品质",
        "Turn it off to remove dark edges live." => "关闭即可立即移除暗角。",
        "Turn it on only if your display supports HDR." => "仅在显示器支持 HDR 时开启。",
        "Turn off to hide gameplay shader compile notices." => "关闭后隐藏编译提示。",
        "Turns HDR on when Windows has it on for the display." => {
            "Windows 为此显示器开启 HDR 时自动启用。"
        }
        "Turns off the sliding and fading animations in this menu." => {
            "关闭菜单滑动和淡入淡出动画。"
        }
        "Ultra Perf" => "极致性能",
        "Ultra Quality" => "极致画质",
        "Ultra Ray-Traced GI" => "极致光追全局光照",
        "Ultra+" => "极致+",
        "Ultra" => "极致",
        "Undo" => "撤销",
        "Unlimited" => "不限",
        "Unlocked" => "已解锁",
        "Unsupported values can break the picture." => "不支持的值可能导致画面异常。",
        "Upscale Quality" => "超分辨率质量",
        "Upscaler" => "超分辨率",
        "Use Beer RR for raw reflections." => "原始反射请使用 Beer RR。",
        "Use Streamline at 2x or higher on RTX 20/30 or 3x or higher on RTX 40, with the unlocker available and Frame Warp off" => {
            "请准备解锁器并关闭帧变形。Streamline 在 RTX 20/30 上需 2 倍以上，RTX 40 上需 3 倍以上。"
        }
        "Use an NVIDIA RTX GPU or disable DLSS 5 NR" => {
            "请使用 NVIDIA RTX 显卡或关闭 DLSS 5 神经渲染。"
        }
        "Uses AMD's frame generation on supported GPUs, up to 2×." => {
            "在兼容显卡上使用 AMD 帧生成，最高 2 倍。"
        }
        "Uses CPU-visible VRAM on supported NVIDIA cards." => {
            "在兼容的 NVIDIA 显卡上使用 CPU 可访问的显存。"
        }
        "Uses Intel's frame generation. Intel Arc supports up to 4×." => {
            "使用 Intel 帧生成，Intel Arc 最高支持 4 倍。"
        }
        "Uses NVIDIA's AI to clean up ray-traced light and reflections." => {
            "使用 NVIDIA AI 改善光追照明与反射。"
        }
        "Uses PS5 engine and shake tuning on PlayStation" => {
            "在 PlayStation 手柄上使用 PS5 引擎和振动调校。"
        }
        "Uses RenoDX to carry the game's SDR grade into HDR." => {
            "通过 RenoDX 将游戏 SDR 调色应用于 HDR。"
        }
        "Uses W/S for gas/brake and Space for handbrake while driving." => {
            "W 加速，S 制动，空格键拉手刹。"
        }
        "Uses more GPU time and video memory. Restart to apply." => {
            "占用更多 GPU 时间和显存，重启生效。"
        }
        "Uses native presenter (no Streamline/XeSS FG). Restart needed." => {
            "需原生呈现，不支持 Streamline 或 XeSS 帧生成。需重启。"
        }
        "Uses the game's motion to generate frames at 2×–6×." => {
            "利用游戏运动信息生成 2 至 6 倍帧。"
        }
        "Using RR Mode" => "使用光线重建模式",
        "VOLUME" => "音量",
        "RAM" => "内存",
        "nits" => "尼特",
        "1% low" => "1% 低帧",
        "VRAM" => "显存",
        "VSync at 60 Hz or below limits frame generation to 2x" => {
            "垂直同步在 60 Hz 及以下限制为 2 倍帧生成。"
        }
        "VSync" => "垂直同步",
        "Variable-rate shading" => "可变速率着色",
        "Vehicle Camera Auto-Center" => "驾驶镜头自动回正",
        "Vehicle detail bias" => "载具细节偏移",
        "Vehicle texture limit" => "载具纹理上限",
        "Vibration in the adaptive triggers." => "调整自适应扳机的振动。",
        "Video Memory Limit" => "显存上限",
        "Video memory the game may use for its assets." => "游戏资源可使用的显存。",
        "View Distance" => "视距",
        "Vignette (Dark Edges)" => "暗角",
        "Volume of the controller speaker." => "调整手柄扬声器音量。",
        "Volumetric full resolution" => "体积全分辨率",
        "Volumetric lighting quality" => "体积光照品质",
        "Volumetric ray-march quality" => "体积光线步进质量",
        "Volumetrics Quality" => "体积效果质量",
        "Waits for the display so frames never tear." => "等待屏幕刷新以避免画面撕裂。",
        "Water Disturber Order" => "水面扰动顺序",
        "Water Quality" => "水面质量",
        "Water lighting quality" => "水面光照品质",
        "Water reflection height" => "水面反射高度",
        "Water reflection width" => "水面反射宽度",
        "Water screen-space reflection" => "水面屏幕反射",
        "Water simulation quality" => "水体模拟品质",
        "Water tessellation" => "水面曲面细分",
        "Water wave simulation" => "水面波浪模拟",
        "Weapon texture limit" => "武器纹理上限",
        "When off, achievement capture and disk writes are disabled." => {
            "关闭后停止记录成就和写入磁盘。"
        }
        "Whether the driving camera swings back behind the car." => "驾驶时镜头是否自动回到车后。",
        "Why?" => "原因",
        "Window Mode" => "窗口模式",
        "Windowed" => "窗口化",
        "Works on RTX 40/50 without Streamline. Restart to apply." => {
            "RTX 40/50 无需 Streamline，重启生效。"
        }
        "XeSS 3x and 4x require Intel Arc" => "XeSS 3 倍和 4 倍需要 Intel Arc。",
        "XeSS supports up to 4x on Intel Arc" => "Intel Arc 上的 XeSS 最高支持 4 倍。",
        "Zero keeps the original brightness." => "设为零可保留原始亮度。",
        "adjusted" => "已调整",
        "auto" => "自动",
        "blocked" => "已阻止",
        "centered" => "居中",
        "de" => "德语",
        "default" => "默认",
        "en" => "英语",
        "es" => "西班牙语",
        "fr" => "法语",
        "game" => "游戏",
        "none" => "无",
        "off" => "关",
        "on" => "开",
        "pl" => "波兰语",
        "pt-BR" => "巴西葡萄牙语",
        "render-frame matrices to reduce character warble;" => "使用渲染帧矩阵减轻角色抖动。",
        "ru" => "俄语",
        "screen edges" => "屏幕边缘",
        "tr" => "土耳其语",
        "ultra+" => "极致+",
        "unlimited" => "不限",
        "zh-CN" => "简体中文",
        "zh-TW" => "繁体中文",
        // Offline achievement names and descriptions shared with the launcher.
        "Secret Achievement Unlocked" => "已解锁隐藏成就",
        "Achievement Unlocked" => "成就已解锁",
        "All Achievements Unlocked · Mythic" => "全部成就已解锁 · 神话",
        "Test Preview" => "测试预览",
        "Shown" => "显示",
        "Hidden" => "隐藏",
        "Keys Arrival" => "初抵群岛",
        "Complete the opening story sequence in Leonida." => "完成莱奥奈达的开场剧情。",
        "Fresh Out of Parole" => "假释新生",
        "Reunite and establish a foothold on the coast." => "与搭档重聚，在海岸站稳脚跟。",
        "First Score" => "第一桶金",
        "Pull off your first major job together." => "携手完成第一笔大买卖。",
        "Vice Lights" => "罪城灯火",
        "Reach the Vice City chapter of the story." => "推进到罪恶都市篇章。",
        "Low Tide, High Stakes" => "潮落险升",
        "Finish the Grassrivers story arc." => "完成草河地区的故事线。",
        "Port Authority" => "港口风云",
        "Complete the Port Gellhorn story chapter." => "完成盖尔霍恩港篇章。",
        "Into the Hills" => "深入群山",
        "Complete the Mount Kalaga story chapter." => "完成卡拉加山篇章。",
        "Neon Fallout" => "霓虹余波",
        "Survive the mid-story turning point." => "在故事中段的转折中幸存。",
        "All Bets In" => "孤注一掷",
        "Complete the penultimate heist setup." => "完成倒数第二次抢劫的准备。",
        "Heat Wave" => "热浪来袭",
        "Escape the state-wide crackdown." => "逃离全州大搜捕。",
        "Point of No Return" => "无法回头",
        "Lock in your plan for the final job." => "确定最后一次行动的计划。",
        "Sunset Over Vice" => "罪城日落",
        "Complete the main story finale." => "完成主线大结局。",
        "State Champion" => "全州冠军",
        "Reach 100% total game completion across Leonida." => "游戏总进度达到 100%。",
        "Daredevil Circuit" => "特技达人",
        "Complete all 250 stunt challenges across the state." => "完成全州 250 项特技挑战。",
        "Jack of All Trades" => "多面手",
        "Try all 9 distinct recreation and side activity types." => "体验全部 9 种休闲和支线活动。",
        "Deadeye Discipline" => "百发百中",
        "Clear all 42 shooting range drills." => "完成 42 项靶场训练。",
        "Airspace Ace" => "空中王牌",
        "Win all 14 drone race courses." => "赢下 14 条无人机赛道。",
        "Street Legend" => "街头传奇",
        "Finish first in 20 sanctioned street and off-road races." => {
            "在 20 场街头或越野比赛中夺冠。"
        }
        "Clean Getaway" => "全身而退",
        "Lose a maximum-level police pursuit." => "甩掉最高通缉等级的警方追捕。",
        "Two-Lane Drift" => "双车道漂移",
        "Hold a clean continuous drift at high speed." => "高速连续漂移且不发生碰撞。",
        "Full Throttle" => "油门到底",
        "Reach top speed in a tuned performance car." => "驾驶改装跑车达到最高时速。",
        "Coastal Flyer" => "海岸飞行家",
        "Pilot an aircraft cleanly under key bridges." => "驾驶飞机安全穿过指定桥梁下方。",
        "Deep Water" => "深水探秘",
        "Explore the reefs and wrecks off the Leonida Keys." => {
            "探索莱奥奈达群岛附近的珊瑚礁和沉船。"
        }
        "Local Legends" => "当地传说",
        "Complete all 8 stranger storylines across Leonida." => "完成 8 条陌生人故事线。",
        "Good Samaritan" => "路见不平",
        "Step in to resolve a roadside world encounter." => "介入并解决一次路边随机事件。",
        "Night Owl" => "夜猫子",
        "Visit a club and take in a full late-night set." => "到夜店欣赏一整场深夜演出。",
        "Inner Calm" => "内心平静",
        "Discover and complete all 18 meditation spots." => "找到全部 18 处冥想点并完成冥想。",
        "Picture Perfect" => "完美构图",
        "Capture and save a scenic shot with Photo Studio." => "在摄影模式拍摄并保存风景照。",
        "Full Deck" => "集齐一套",
        "Assemble all 3 collectible card sets." => "集齐全部 3 套收藏卡。",
        "Checked In Everywhere" => "打卡达人",
        "Log in at all 100 social check-in landmarks." => "在全部 100 处社交地标打卡。",
        "Challenge Accepted" => "接受挑战",
        "Complete 50 gameplay and mastery challenges." => "完成 50 项玩法及精通挑战。",
        "Custom Ride" => "专属座驾",
        "Fully upgrade a personal vehicle at a mod shop." => "在改装店将一辆个人载具升至满级。",
        "Fresh Fit" => "焕然一新",
        "Assemble a custom outfit across every apparel slot." => {
            "为全部服饰栏位搭配一套自定义造型。"
        }
        "Motorhead" => "汽车迷",
        "Drive 100 unique vehicle models across Leonida." => "驾驶 100 种不同车型。",
        "Open Water" => "驶向开阔水域",
        "Cross the channel on a personal watercraft." => "驾驶水上摩托穿越海峡。",
        "Swamp Runner" => "沼泽飞驰",
        "Navigate the wetlands at speed in an airboat." => "驾驶气垫船高速穿越湿地。",
        "Backcountry Tracker" => "荒野追踪者",
        "Observe rare wildlife in the northern wilds." => "在北部荒野观察珍稀动物。",
        "Silent Approach" => "悄然接近",
        "Clear an enemy compound without tripping an alarm." => "不触发警报清除一处敌方据点。",
        "Vault Cracker" => "金库克星",
        "Crack all 5 regional bank vaults." => "打开全部 5 座地区银行金库。",
        "High Roller" => "豪赌客",
        "Win a big payout at a local wagering venue." => "在当地娱乐场所赢得大奖。",
        "Cartographer" => "地图绘制者",
        "Reveal all 52 map regions across Leonida." => "探索全部 52 个地图区域。",
        "Turf Cleared" => "地盘清理",
        "Shut down all 9 rival gang operations." => "捣毁 9 处敌对帮派据点。",
        "Partner Sync" => "默契搭档",
        "Execute a seamless dual-character takedown." => "完成一次无缝双人击倒。",
        "Bounty Hunter" => "赏金猎人",
        "Bring in a high-value bail target alive." => "活捉一名高价值逃犯。",
        "Off the Grid" => "销声匿迹",
        "Evade search helicopters from the wilderness." => "在荒野中躲过直升机搜查。",
        "Urban Legend" => "都市传说",
        "Uncover a hidden Leonida urban myth encounter." => "发现隐藏的都市传说事件。",
        "Crossroads" => "十字路口",
        "Reach 500 cumulative world reputation choices." => "累计完成 500 次影响声望的选择。",
        "Air Support" => "空中支援",
        "Land a helicopter on a downtown skyscraper pad." => {
            "驾驶直升机降落在市中心摩天楼的停机坪。"
        }
        "Precision Driver" => "精准驾驶",
        "Finish a timed point-to-point run with zero collisions." => "零碰撞完成一次点到点计时赛。",
        "Arsenal Ready" => "整装待发",
        "Customize a full loadout with optics and grips." => "为整套武器配置瞄具和握把。",
        "Dirty Money" => "不义之财",
        "Collect 250,000 in marked bills." => "收集 250,000 元带标记钞票。",
        "Big Spender" => "挥金如土",
        "Spend 100,000 across shops and services." => "在商店和服务项目中消费 100,000 元。",
        "Real Estate Mogul" => "地产大亨",
        "Acquire all 8 purchasable garages." => "购入全部 8 座可购买的车库。",
        "Scooter Duo" => "双人骑行",
        "Cruise 10 miles alongside your partner on scooters." => "和搭档并排骑踏板车行驶 10 英里。",
        "King of Leonida" => "莱奥奈达之王",
        "Unlock all 54 base achievements." => "解锁全部 54 项基础成就。",
        _ => s,
    }
}

pub fn translate(s: &str) -> Cow<'_, str> {
    let translated = label(s);
    if translated != s || s.len() < 5 {
        return Cow::Borrowed(translated);
    }
    // Format only known messages. Keep user data such as filenames verbatim.
    for (prefix, text) in [
        ("Search: ", "搜索："),
        ("Screenshot saved to ", "截图已保存到 "),
        ("Couldn't save screenshot: ", "截图保存失败："),
        ("Preset exported to ", "预设已导出到 "),
    ] {
        if let Some(rest) = s.strip_prefix(prefix) {
            return Cow::Owned(format!("{text}{rest}"));
        }
    }
    if let Some(n) = s.strip_suffix(" settings need a game restart to apply") {
        return Cow::Owned(format!("{n} 项设置需重启游戏生效"));
    }
    if let Some(n) = s
        .strip_suffix(" nits")
        .filter(|n| n.bytes().all(|b| b.is_ascii_digit()))
    {
        return Cow::Owned(format!("{n} 尼特"));
    }
    if let Some(path) = s
        .strip_prefix("Saved ")
        .and_then(|s| s.strip_suffix(" — Saved locally, nothing is uploaded automatically."))
    {
        return Cow::Owned(format!("已保存至本地 {path}，不会自动上传。"));
    }
    if let Some(rt) = s
        .strip_prefix("Beer RR on: DLSS + Ray Reconstruction + RT ")
        .and_then(|s| s.strip_suffix(" (restart to apply)"))
    {
        return Cow::Owned(format!(
            "已开启 Beer RR、DLSS、光线重建和光追（{}），重启生效",
            label(rt)
        ));
    }
    if let Some((key, value)) = s
        .strip_prefix("Couldn't change ")
        .and_then(|s| s.split_once(", kept "))
    {
        return Cow::Owned(format!("无法更改{}，已保留{}", label(key), label(value)));
    }
    if let Some(key) = s.strip_suffix(" changed but couldn't be saved") {
        return Cow::Owned(format!("{}已更改，但无法保存", label(key)));
    }
    if let Some((key, value)) = s
        .strip_prefix("Auto-Fix: ")
        .and_then(|s| s.split_once(" turned "))
    {
        return Cow::Owned(format!("自动修复已将{}设为{}", label(key), label(value)));
    }
    if let Some(n) = s
        .strip_prefix("Auto-Fix changed ")
        .and_then(|s| s.strip_suffix(" settings"))
    {
        return Cow::Owned(format!("自动修复已更改 {n} 项设置"));
    }
    let (status, more) = s.split_once(" · +").unwrap_or((s, ""));
    if let Some((name, state @ ("blocked" | "adjusted"))) = status.rsplit_once(' ') {
        let mut line = format!("{}{}", label(name), label(state));
        if let Some(n) = more.strip_suffix(" more") {
            line.push_str(&format!("，另有 {n} 项"));
        }
        return Cow::Owned(line);
    }
    if let Some((
        kind @ ("Test Preview" | "Achievement Unlocked" | "Secret Achievement Unlocked"),
        score,
    )) = s.split_once(" · ")
    {
        return Cow::Owned(format!("{} · {}", label(kind), label(score)));
    }
    if let Some((filter @ ("All" | "Unlocked" | "Locked"), count)) = s.split_once(" (") {
        return Cow::Owned(format!("{} ({count}", label(filter)));
    }
    if let Some(n) = s.strip_suffix(" Unlocked") {
        return Cow::Owned(format!("已解锁 {n}"));
    }
    if let Some((name, state)) = s
        .strip_prefix("External mod active (")
        .and_then(|s| s.split_once(") — LMB toasts "))
    {
        let state = match state {
            "paused (Auto)" => "暂停（自动）",
            "forced On" => "强制开启",
            _ => "关闭",
        };
        return Cow::Owned(format!("外部模组运行中（{name}），内置通知{state}"));
    }
    if s.starts_with("Frame generation off")
        || s.contains(" fps cap")
        || s.contains(" fell back to 1×")
        || s.ends_with(" paused")
    {
        return Cow::Owned(
            s.replace("Frame generation off", "帧生成已关闭")
                .replace(" fps cap", " FPS 上限")
                .replace(" fell back to 1×", " 已回退到 1 倍")
                .replace(" paused", " 已暂停"),
        );
    }
    Cow::Borrowed(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_dynamic_feedback_without_changing_paths_or_numbers() {
        assert_eq!(
            translate("2 settings need a game restart to apply"),
            "2 项设置需重启游戏生效"
        );
        assert_eq!(translate("1200 nits"), "1200 尼特");
        assert_eq!(translate("Search: HDR_"), "搜索：HDR_");
        assert_eq!(
            translate("Preset exported to presets/昼夜.toml"),
            "预设已导出到 presets/昼夜.toml"
        );
        assert_eq!(translate("Unlocked (4)"), "已解锁 (4)");
        assert_eq!(translate("Test Preview · Bronze"), "测试预览 · 青铜");
        assert_eq!(translate("FP16"), "FP16");
        assert_eq!(translate("DLSS"), "DLSS");
    }
}
