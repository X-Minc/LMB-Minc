use larp_ingame_ui::showcase;
use larp_ui::primitives::OutputSpec;
use larp_ui::text::{ATLAS_SIZE, TextSystem, Weight};

// This integration test runs in its own process because the engine language is global.
#[test]
fn chinese_overlay_builds_with_the_system_font() {
    let mut text = TextSystem::new();
    if !text.has_glyph(Weight::Regular, '中') {
        eprintln!("No system Chinese font, using English fallback");
        return;
    }
    larp_core::i18n::set_language(Some("zh-CN"));
    assert_eq!(larp_core::i18n::language(), "zh-CN");
    let spec = OutputSpec::new(1280, 720, 1);
    let frames = showcase::frames(spec, &mut text).unwrap();
    if let Some(dir) = std::env::var_os("LMB_OVERLAY_SCREENSHOTS") {
        let bg = larp_ui::raster::Image::new(1280, 720);
        for (name, packet) in &frames[3..] {
            let img = larp_ui::raster::render(
                packet,
                &bg,
                text.atlas().pixels(),
                ATLAS_SIZE,
                Default::default(),
            );
            larp_ui::soft::write_png(&img, &std::path::Path::new(&dir).join(name)).unwrap();
        }
    }
}
