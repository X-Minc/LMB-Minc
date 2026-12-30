//! Shared by the launcher and the in-game menu. Measure the translated paragraph
//! with the same font, pixel size and kerning as the glyph renderer.
use super::*;

fn can_break(left: char, right: char) -> bool {
    // Keep opening/closing punctuation with its neighbour and preserve Latin
    // names, dimensions and version numbers in otherwise Chinese paragraphs.
    let word = |c: char| c.is_ascii_alphanumeric() || "_-.×".contains(c);
    !"（【《「『“‘([{".contains(left)
        && !"，。；：！？、）】》」』”’…,.!?:;%)]}".contains(right)
        && !(word(left) && word(right))
        && (left.is_whitespace() || right.is_whitespace() || left >= '\u{2e80}' || right >= '\u{2e80}')
}

impl Painter<'_> {
    pub(super) fn wrap_lines(
        &mut self,
        s: &str,
        max_w: f32,
        token: TypeToken,
        mut line: impl FnMut(&mut Self, &str, usize),
    ) -> usize {
        let localized = (self.translate)(s);
        let px = self.text_px(token);
        let font = weight(token);
        let mut count = 0;
        for paragraph in localized.lines() {
            let mut rest = paragraph.trim_end();
            if rest.is_empty() {
                line(self, "", count);
                count += 1;
            }
            while !rest.is_empty() {
                let mut pen = 0.;
                let mut previous = None;
                let mut boundary = None;
                let mut end = rest.len();
                for (i, c) in rest.char_indices() {
                    if let Some(prev) = previous {
                        if can_break(prev, c) {
                            boundary = Some(i);
                        }
                        pen += self.text.kern(font, px, prev, c);
                    }
                    pen += self.text.glyph(font, px, c).advance;
                    if i > 0 && pen > max_w * self.s {
                        // A single long path or identifier still has to make progress.
                        end = boundary.unwrap_or(i);
                        break;
                    }
                    previous = Some(c);
                }
                let text = rest[..end].trim_end();
                if !text.is_empty() {
                    line(self, text, count);
                    count += 1;
                }
                rest = rest[end..].trim_start();
            }
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_labels_wrap_without_stranding_punctuation_or_splitting_short_names() {
        let mut packet = FramePacket::with_capacity();
        let mut text = TextSystem::new();
        let mut p = Painter::new(&mut packet, &mut text);
        let token = ty::LABEL;
        let width = p.measure("XInput 10", token, false).max(p.measure("地图手柄", token, false));
        let mut lines = Vec::new();
        let s = "手柄输入XInput优先，断开后回退到 SDL。\n\n使用（自动）模式\nverylongidentifier_without_spaces";
        let n = p.wrap_lines(s, width, token, |p, l, _| {
            assert!(p.measure(l, token, false) <= width + 0.01, "{l}");
            assert!(!l.starts_with(['，', '。', '）']) && !l.ends_with('（'), "{l}");
            lines.push(l.to_string());
        });
        assert!(lines.iter().any(|l| l.contains("XInput")));
        assert!(lines.iter().any(String::is_empty));
        assert_eq!(lines.concat().replace(' ', ""), s.replace([' ', '\n'], ""));
        assert_eq!(p.wrapped_height(s, width, token), n as f32 * token.line);
    }
}
