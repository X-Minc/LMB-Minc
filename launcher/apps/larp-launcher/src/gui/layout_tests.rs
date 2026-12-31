use super::*;
use larp_ui::primitives::Kind as QuadKind;
use std::collections::BTreeSet;

pub(super) fn check_layout(a: &AppState, w: u32, h: u32) -> Result<()> {
    let visible = a
        .hits
        .iter()
        .filter(|hit| hit.part != Part::Label && hit.slot & a.mask != 0);
    for hit in visible {
        let r = hit.rect;
        let (cx, cy) = (r.x + r.w * 0.5, r.y + r.h * 0.5);
        // An item at the scrolling list's boundary can be only partly on screen.
        if a.page.list() && hit.clip.y > 0. && !hit.clip.contains(cx, cy) {
            continue;
        }
        ensure!(
            r.x >= 0. && r.right() <= w as f32 && r.y >= 0. && r.bottom() <= h as f32,
            "off screen {} {:?}",
            hit.node,
            r
        );
        let got = a.hits.test(cx, cy, a.displayed, a.mask);
        ensure!(
            got.is_some_and(|other| other.node == hit.node),
            "covered {} {:?} at ({cx},{cy}) by {:?}",
            hit.node,
            hit.part,
            got.map(|g| g.node)
        );
    }
    if a.page == Page::Home {
        let rect = |id| a.hits.iter().find(|h| h.node == id).unwrap().rect;
        ensure!(rect(PLAY).bottom() < rect(HOME_MODS_PILL).y);
        if a.writable() {
            ensure!(rect(HOME_MODS_PILL).bottom() < rect(PRESET).y);
            if let Some(last) = a.hits.iter().find(|h| h.node == HEALTH_ROW + 4) {
                ensure!(last.rect.bottom() < rect(PRESET).y);
            }
        }
    }
    if a.page == Page::Diagnostics {
        // The second line used to sit on the bottom border, although it
        // overlapped no other glyphs. Verify the actual card insets as well.
        for id in DIAG_FIRST..DIAG_FIRST + 5 {
            let r = a
                .hits
                .iter()
                .find(|h| h.node == id && h.part == Part::Button)
                .unwrap()
                .rect;
            let mut ink = 0;
            for q in a
                .packet
                .quads()
                .iter()
                .filter(|q| q.kind() == QuadKind::Glyph)
            {
                let [x0, y0, _, y1] = q.rect;
                if r.contains(x0, (y0 + y1) * 0.5) {
                    ensure!(
                        y0 >= r.y + 2. && y1 <= r.bottom() - 2.,
                        "diagnostic {id} crosses the card border"
                    );
                    ink += 1;
                }
            }
            ensure!(ink > 3, "missing diagnostic text on card {id}");
        }
    }
    // Compare actual opaque glyph pixels inside the renderer's clips. Consecutive
    // glyphs in a word may intentionally touch because of font kerning.
    let atlas = a.text.as_ref().unwrap().atlas().pixels();
    let mut glyphs = Vec::new();
    for q in a
        .packet
        .quads()
        .iter()
        .filter(|q| q.kind() == QuadKind::Glyph)
    {
        let clip = a.packet.clips()[q.clip as usize];
        let [x0, y0, x1, y1] = q.rect;
        let bounds = [
            x0.max(clip[0]),
            y0.max(clip[1]),
            x1.min(clip[2]),
            y1.min(clip[3]),
        ];
        if bounds[0] >= bounds[2] || bounds[1] >= bounds[3] {
            continue;
        }
        ensure!(
            x0 >= 0. && x1 <= w as f32,
            "text exceeds width {:?}",
            q.rect
        );
        glyphs.push((bounds, q));
    }
    let ink = |q: &larp_ui::primitives::QuadInstance, x: usize, y: usize| {
        let u = q.uv[0] as usize + x - q.rect[0] as usize;
        let v = q.uv[1] as usize + y - q.rect[1] as usize;
        atlas[v * larp_ui::text::ATLAS_SIZE as usize + u] >= 128
    };
    for (i, (r, q)) in glyphs.iter().enumerate() {
        for (s, other) in &glyphs[..i.saturating_sub(1)] {
            if s[2] <= r[0] || s[0] >= r[2] || s[3] <= r[1] || s[1] >= r[3] {
                continue;
            }
            for y in r[1].max(s[1]) as usize..r[3].min(s[3]) as usize {
                for x in r[0].max(s[0]) as usize..r[2].min(s[2]) as usize {
                    ensure!(
                        !(ink(q, x, y) && ink(other, x, y)),
                        "overlapping text at {x},{y}"
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
fn launcher_resolution_matrix() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut a = app(dir.path())?;
    a.crash = Some(preflight::decode_crash(0x887A0005u32 as i32, dir.path()));
    a.health = Some(preflight::HealthReport {
        checks: [
            "system.pagefile",
            "windows.power_plan",
            "windows.developer_mode",
            "game",
            "device",
        ]
        .into_iter()
        .map(|id| preflight::HealthCheck {
            id: id.into(),
            title: "System health".into(),
            severity: preflight::HealthSeverity::Warning,
            detail: "No game found. You can change settings now and choose a folder later.".into(),
            action: None,
        })
        .collect(),
        ..Default::default()
    });
    let mut sizes = BTreeSet::from([
        (1008, 641),
        (1536, 864),
        (1707, 960),
        (2048, 1152),
        (3440, 1440),
        (1024, 680),
        (1024, 768),
        (1280, 800),
        (1366, 768),
        (1600, 900),
        (1600, 1000),
        (2160, 1440),
        (1080, 1920),
    ]);
    for (token, _) in ROWS[key("resolution")].choices() {
        if let Some((w, h)) = token.split_once('x') {
            sizes.insert((w.parse()?, h.parse()?));
        }
    }
    if std::env::var_os("LMB_LAYOUT_QUICK").is_some() {
        sizes = BTreeSet::from([(1008, 641), (1280, 800), (1920, 1080)]);
    }
    let mut errors = Vec::new();
    let mut frames = 0;
    let pages = [
        Page::Setup(1),
        Page::Setup(2),
        Page::Setup(3),
        Page::Pictures,
        Page::Lighting,
        Page::Diagnostics,
        Page::Achievements,
        Page::Shader,
        Page::Saves,
        Page::Snapshots,
        Page::Launching,
        Page::Crash,
    ];
    for &(w, h) in &sizes {
        for language in ["zh-CN", "en"] {
            a.package_version = "1.1.0 Hotfix  ·  MapPad".into();
            a.set_row(key("language"), language)?;
            for page in PAGES.into_iter().chain(pages) {
                a.goto(page);
                a.until = 0.;
                let states = if page == Page::Controls {
                    5
                } else if page.list() {
                    3
                } else if page == Page::Home {
                    4
                } else {
                    1
                };
                for state in 0..states {
                    let full = state != 0;
                    a.raw_tweaks = full;
                    a.game = full.then(|| {
                        dir.path()
                            .join("very long folder name")
                            .join("游戏本体")
                            .join("game.exe")
                    });
                    if page.list() {
                        a.focus = a.first_row();
                        if page == Page::Controls && state >= 3 {
                            a.launcher_pad =
                                "Launcher · SDL · Nintendo Switch Pro Controller".into();
                            a.pad_status = vec![
                                "Bundled SDL 3.4.20 verified".into(),
                                "Last run loaded SDL".into(),
                                "Detected last run · Nintendo Switch Pro Controller".into(),
                                "Detected last run · Xbox 360 Controller".into(),
                            ];
                            a.focus = row_id("minc_pad_backend");
                            if state == 4 {
                                a.open_choice = Some(key("minc_pad_backend"));
                            }
                            a.reveal = true;
                        }
                        if state == 2 {
                            if page == Page::Graphics {
                                a.focus = row_id("rr_mode");
                                a.reveal = true;
                                a.preset_notice =
                                    Some("Long preset notice · 预设保存提示 ".repeat(30));
                            } else {
                                a.scroll = a.scroll_max;
                            }
                        }
                    }
                    if page == Page::Home {
                        a.cfg.achievements.enabled = state != 1;
                        a.launch_error = (state >= 2).then(|| "Game not found".to_owned());
                        a.banner = (state == 3).then(|| "Read only".to_owned());
                        a.external = state == 3;
                    }
                    a.paint(OutputSpec::new(w, h, 1))?;
                    a.soft_publish();
                    frames += 1;
                    if let Err(e) = check_layout(&a, w, h) {
                        errors.push(format!("{language} {page:?} {w}x{h} state={state} {e}"));
                    }
                    if (w, h) == (1280, 800)
                        && (page == Page::Pictures || (language == "zh-CN" && (page == Page::Diagnostics
                            || (page == Page::Controls && state == 3)
                            || (page == Page::Graphics && state == 2))))
                        && let Some(out) = std::env::var_os("LMB_GUI_TEST_SCREENSHOTS")
                    {
                        let img = a.software();
                        image::RgbaImage::from_raw(img.width, img.height, img.rgba)
                            .context("Layout preview")?
                            .save(PathBuf::from(out).join(format!("{language}-{page:?}-{state}.png")))?;
                    }
                    if page == Page::Home {
                        if (w, h) == (1280, 800)
                            && let Some(out) = std::env::var_os("LMB_GUI_TEST_SCREENSHOTS")
                        {
                            let img = a.software();
                            image::RgbaImage::from_raw(img.width, img.height, img.rgba)
                                .context("Home preview")?
                                .save(PathBuf::from(out).join(format!("{language}-home-{state}.png")))?;
                        }
                        a.cfg.achievements.enabled = true;
                        a.external = false;
                        a.launch_error = None;
                        a.banner = None;
                    }
                    a.preset_notice = None;
                }
            }
            // Exercise each description at its actual width and leave the
            // existing home, list and toast fixtures untouched.
            let saved = a.cfg.clone();
            a.cfg.display.resolution = "1920x1080".into();
            a.cfg.graphics.upscaler = "dlss".into();
            a.cfg.graphics.upscaler_mode = "quality".into();
            ROWS[key("ray_reconstruction")].set(&mut a.cfg, "on");
            for name in [
                "prewarm_tier",
                "upscaler_mode",
                "rr_mode",
                "sharpening",
                "sharpen_mode",
                "fg_multiplier",
            ] {
                if name == "fg_multiplier" {
                    ROWS[key(name)].set(&mut a.cfg, "2x");
                }
                a.cfg.graphics.rr_mode = if name == "rr_mode" {
                    "balanced"
                } else {
                    "default"
                }
                .into();
                a.recheck();
                // Allow the same preview on hosts with no physical RTX card.
                a.pipeline.upscaler.effective = "dlss".into();
                a.pipeline.ray_reconstruction.effective = "on".into();
                if name == "fg_multiplier" {
                    a.pipeline.fg_multiplier = FgMultiplier::X2;
                }
                a.goto(if name == "prewarm_tier" {
                    Page::PreLaunch
                } else {
                    Page::Graphics
                });
                a.until = 0.;
                a.focus = row_id(name);
                a.reveal = true;
                a.paint(OutputSpec::new(w, h, 1))?;
                a.soft_publish();
                frames += 1;
                ensure!(
                    a.detail_row == row_id(name) && a.detail_view.is_some(),
                    "{language}: {name}"
                );
                if let Err(e) = check_layout(&a, w, h) {
                    errors.push(format!("{language} {name} {w}x{h} {e}"));
                }
                if (w, h) == (1280, 800)
                    && let Some(out) = std::env::var_os("LMB_GUI_TEST_SCREENSHOTS")
                {
                    let img = a.software();
                    image::RgbaImage::from_raw(img.width, img.height, img.rgba)
                        .context("Description preview")?
                        .save(PathBuf::from(out).join(format!(
                            "{}-{name}.png",
                            if language == "en" { "en" } else { "cn" }
                        )))?;
                }
                ensure!(
                    a.detail_limit == 0.,
                    "{language} {w}x{h} {name} unexpectedly needs scrolling by {}",
                    a.detail_limit
                );
            }
            a.cfg = saved;
            a.recheck();
        }
    }
    println!(
        "Checked {} sizes and {frames} layouts: {sizes:?}",
        sizes.len()
    );
    ensure!(
        errors.is_empty(),
        "{} layout errors: {}",
        errors.len(),
        errors.join("\n")
    );
    Ok(())
}

#[test]
fn long_chinese_detail_scrolls_independently_of_the_settings_list() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut a = app(dir.path())?;
    a.set_row(key("language"), "zh-CN")?;
    a.goto(Page::Graphics);
    a.preset_notice = Some("预设保存成功 · DLSS XInput 文件夹名称很长。".repeat(40));
    a.until = 0.;
    a.focus = row_id("rr_mode");
    for (w, h) in [(1008, 641), (1280, 800), (2560, 1600)] {
        a.paint(OutputSpec::new(w, h, 1))?;
        a.soft_publish();
        let view = a.detail_view.context("settings detail viewport")?;
        ensure!(a.detail_limit > 0.);
        let export = a
            .hits
            .iter()
            .find(|h| h.node == PRESET_EXPORT)
            .context("export")?
            .rect;
        ensure!(view.bottom() < export.y && export.bottom() < h as f32);
        let before = a.scroll;
        a.input(Input::Move(view.x + 5., view.y + 5.))?;
        a.input(Input::Wheel(-1000.))?;
        assert_eq!(a.detail_scroll, a.detail_limit);
        assert_eq!(a.scroll, before);
        a.paint(OutputSpec::new(w, h, 1))?;
        a.soft_publish();
        check_layout(&a, w, h)?;
        let bottom = a.detail_scroll;
        a.input(Input::Key(33))?;
        ensure!(a.detail_scroll < bottom);
        a.input(Input::Key(34))?;
        assert_eq!(a.detail_scroll, bottom);
        a.input(Input::Wheel(1000.))?;
        assert_eq!(a.detail_scroll, 0.);
    }
    a.goto(Page::Controls);
    assert_eq!(a.detail_limit, 0.);
    assert!(a.detail_view.is_none());
    Ok(())
}

#[test]
fn chinese_descriptions_follow_effective_quality_and_search() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut a = app(dir.path())?;
    a.set_row(key("language"), "zh-CN")?;
    a.goto(Page::Graphics);
    for (name, query) in [
        ("prewarm_tier", "游玩记录"),
        ("rr_mode", "整个场景"),
        ("upscaler_mode", "单独指定"),
        ("sharpening", "噪点"),
        ("sharpen_mode", "局部对比度"),
    ] {
        let about = ROWS[key(name)].about;
        ensure!(
            !about.is_empty() && crate::zh::translate(about).contains(query),
            "{name}"
        );
        a.settings_search = query.into();
        ensure!(
            a.items().contains(&Item::Row(key(name))),
            "Chinese description search: {name}"
        );
    }
    assert!(!ROWS[key("prewarm_tier")].about.contains("Smart"));
    a.settings_search.clear();
    a.cfg.display.resolution = "1920x1080".into();
    a.cfg.graphics.upscaler_mode = "quality".into();
    a.cfg.graphics.rr_mode = "default".into();
    a.pipeline.upscaler.effective = "dlss".into();
    a.pipeline.ray_reconstruction.effective = "on".into();
    for mode in ["default", "balanced"] {
        a.cfg.graphics.rr_mode = mode.into();
        for name in ["upscaler_mode", "rr_mode"] {
            let (note, size) = a.scale_help(name);
            let size = size.context("DLSS estimated input")?;
            let cn = crate::zh::translate(&size);
            if mode == "default" {
                assert!(crate::zh::translate(note).contains("67%"));
                assert_eq!(cn, "预计内部渲染尺寸  1280 × 720");
            } else {
                assert!(crate::zh::translate(note).contains("58%"));
                assert_eq!(cn, "光线重建优先 · 预计输入  1120 × 624");
            }
        }
    }
    a.pipeline.ray_reconstruction.effective = "off".into();
    let (note, size) = a.scale_help("rr_mode");
    assert!(crate::zh::translate(note).contains("未启用") && size.is_none());
    assert!(
        a.scale_help("upscaler_mode")
            .1
            .unwrap()
            .contains("1280 × 720")
    );
    a.pipeline.upscaler.effective = "off".into();
    let (note, size) = a.scale_help("upscaler_mode");
    assert!(crate::zh::translate(note).contains("已关闭") && size.is_none());
    Ok(())
}
