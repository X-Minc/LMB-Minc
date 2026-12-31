use super::paint::{AMBER, CYAN, PANEL, SUB, WHITE, boxy, fit, label};
use super::*;

pub(super) const PIC_OPEN: u32 = 2400;
pub(super) const PIC_NEW: u32 = 2401;
pub(super) const PIC_RESET: u32 = 2402;
pub(super) const PIC_CONFIRM: u32 = 2403;
pub(super) const PIC_CANCEL: u32 = 2404;
const PIC_PREV: u32 = 2405;
const PIC_NEXT: u32 = 2406;
const PIC_BUILTIN: u32 = 2410;
pub(super) const PIC_FIRST: u32 = 2420;
pub(super) const PIC_ROWS: usize = 5;
pub(super) const PIC_END: u32 = PIC_FIRST + PIC_ROWS as u32 * 4 - 1;

#[derive(Clone)]
pub(super) enum Edit {
    New,
    Rename(Preset),
    Replace(Preset),
    Delete(Preset),
    Reset,
}

#[derive(Default)]
pub(super) struct PictureManager {
    pub(super) page: usize,
    pub(super) name: String,
    pub(super) pending: Option<Edit>,
}

impl PictureManager {
    pub(super) fn entering_name(&self) -> bool {
        matches!(self.pending, Some(Edit::New | Edit::Rename(_)))
    }
}

impl AppState {
    pub(super) fn picture_action(&mut self, id: u32) -> Result<()> {
        if id == PIC_CANCEL {
            self.pictures.pending = None;
            self.focus = PIC_NEW;
            return Ok(());
        }
        self.require_settings_writer()?;
        self.sync_external_if_clean();
        if id == PIC_CONFIRM {
            let Some(edit) = self.pictures.pending.clone() else {
                return Ok(());
            };
            self.commit_picture(edit)?;
            self.pictures.pending = None;
            self.focus = PIC_NEW;
            return Ok(());
        }
        if self.pictures.pending.is_some() {
            return Ok(());
        }
        self.pictures.name.clear();
        let count = BUILTIN_PRESETS.len();
        let edit = match id {
            PIC_NEW => Edit::New,
            PIC_RESET => Edit::Reset,
            PIC_PREV => {
                self.pictures.page = self.pictures.page.saturating_sub(1);
                return Ok(());
            }
            PIC_NEXT => {
                if count + (self.pictures.page + 1) * PIC_ROWS < self.presets.len() {
                    self.pictures.page += 1;
                }
                return Ok(());
            }
            PIC_BUILTIN..PIC_FIRST => {
                let i = (id - PIC_BUILTIN) as usize;
                if i < count {
                    self.preset(i)?;
                }
                return Ok(());
            }
            PIC_FIRST..=PIC_END => {
                let row = (id - PIC_FIRST) as usize;
                let i = count + self.pictures.page * PIC_ROWS + row / 4;
                let p = self.presets.get(i).context("Reopen the preset manager")?.clone();
                match row % 4 {
                    0 => {
                        self.preset(i)?;
                        return Ok(());
                    }
                    1 => Edit::Replace(p),
                    2 => {
                        self.pictures.name = p.name.clone();
                        Edit::Rename(p)
                    }
                    _ => Edit::Delete(p),
                }
            }
            _ => return Ok(()),
        };
        self.pictures.pending = Some(edit);
        self.focus = PIC_CANCEL;
        Ok(())
    }

    fn commit_picture(&mut self, edit: Edit) -> Result<()> {
        let name = self.pictures.name.trim();
        let mut selected = None;
        match edit {
            Edit::Reset => {
                let preset = presets::capture_picture(&LmbConfig::default().document(), "Custom");
                self.apply_template(&preset)?;
                self.toast("Defaults restored. Saved presets are unchanged.".into(), self.undo.clone());
            }
            Edit::Delete(p) => {
                preset_library::delete_picture(&self.root, &p)?;
                self.toast("Preset deleted. Current settings are unchanged.".into(), None);
            }
            Edit::Rename(p) => {
                let active = self.active_preset() == p.name;
                let mut renamed = p.clone();
                renamed.name = name.to_owned();
                preset_library::store_picture(&self.root, Some(&p), &renamed)?;
                if active {
                    selected = Some(renamed);
                }
                self.toast("Preset renamed".into(), None);
            }
            Edit::New | Edit::Replace(_) => {
                let old = if let Edit::Replace(ref p) = edit {
                    Some(p)
                } else {
                    None
                };
                let name = old.map_or(name, |p| p.name.as_str());
                let picture = presets::capture_picture(&self.settings, name);
                preset_library::store_picture(&self.root, old, &picture)?;
                selected = Some(picture);
            }
        }
        self.presets = preset_library::discover(&self.root);
        if let Some(p) = selected {
            self.save_now("Graphics preset saved", |cfg| {
                cfg.edit_document(|doc| {
                    doc.set("meta", "launcher_preset", p.name.as_str());
                    let digest = preset_library::settings_fingerprint(doc);
                    doc.set("meta", "launcher_preset_settings", digest.as_str());
                });
                Ok(())
            })?;
            if let Some(i) = self.presets.iter().position(|x| x.name == p.name) {
                self.pictures.page = i.saturating_sub(BUILTIN_PRESETS.len()) / PIC_ROWS;
            }
            self.toast(format!("Current preset · {}", p.name), None);
        }
        let last = self.presets.len().saturating_sub(BUILTIN_PRESETS.len() + 1) / PIC_ROWS;
        self.pictures.page = self.pictures.page.min(last);
        Ok(())
    }

    pub(super) fn paint_pictures(&mut self, p: &mut Painter, x: f32, y: f32) {
        self.back(p, x, y, "Graphics presets");
        let current = self.active_preset().to_owned();
        let name = fit(p, preset_library::display_name(&current), 640., 18.);
        label(
            p,
            &format!("Current settings  ·  {name}"),
            x + 490.,
            y + 130.,
            18.,
            CYAN,
        );
        if let Some(edit) = self.pictures.pending.clone() {
            let (title, prompt) = match edit {
                Edit::New => ("Save as new preset", "Enter a name and press Enter to save.".into()),
                Edit::Rename(old) => ("Rename preset", format!("Previous name · {}", old.name)),
                Edit::Replace(old) => (
                    "Overwrite this preset?",
                    format!("Replace all graphics settings in “{}”.", old.name),
                ),
                Edit::Delete(old) => (
                    "Delete this preset?",
                    format!("Delete “{}” and keep the current graphics settings.", old.name),
                ),
                Edit::Reset => (
                    "Restore defaults?",
                    "Reset graphics, lighting and VRAM settings. Saved presets and game saves will be kept.".into(),
                ),
            };
            boxy(p, Rect::new(x + 190., y + 200., 900., 335.), PANEL);
            label(p, title, x + 230., y + 262., 25., WHITE);
            let prompt = fit(p, &prompt, 815., 17.);
            label(p, &prompt, x + 230., y + 309., 17., SUB);
            if self.pictures.entering_name() {
                let field = Rect::new(x + 230., y + 337., 810., 55.);
                boxy(p, field, paint::BASE);
                let mut shown = self.pictures.name.as_str();
                while !shown.is_empty() && p.measure(shown, paint::ty(19.), false) > 760. {
                    shown = &shown[shown.chars().next().unwrap().len_utf8()..];
                }
                label(
                    p,
                    &format!("{shown}|"),
                    field.x + 16.,
                    field.y + 35.,
                    19.,
                    CYAN,
                );
            }
            self.button(
                p,
                PIC_CANCEL,
                Rect::new(x + 230., y + 438., 190., 48.),
                "Cancel",
                false,
            );
            self.button(
                p,
                PIC_CONFIRM,
                Rect::new(x + 824., y + 438., 216., 48.),
                "Confirm",
                true,
            );
            return;
        }
        label(p, "Built-in presets", x + 48., y + 194., 20., WHITE);
        for (i, b) in BUILTIN_PRESETS.iter().enumerate() {
            self.button(
                p,
                PIC_BUILTIN + i as u32,
                Rect::new(x + 48. + i as f32 * 238., y + 214., 226., 48.),
                preset_library::display_name(&b.name),
                b.name == current,
            );
        }
        let start = BUILTIN_PRESETS.len() + self.pictures.page * PIC_ROWS;
        let count = self.presets.len().saturating_sub(BUILTIN_PRESETS.len());
        label(
            p,
            &format!("My presets  ·  {}", count),
            x + 48.,
            y + 320.,
            20.,
            WHITE,
        );
        self.button(
            p,
            PIC_NEW,
            Rect::new(x + 286., y + 287., 240., 44.),
            "Save current settings",
            true,
        );
        self.button(
            p,
            PRESET_IMPORT,
            Rect::new(x + 538., y + 287., 176., 44.),
            "Import preset",
            false,
        );
        self.button(
            p,
            PRESET_EXPORT,
            Rect::new(x + 726., y + 287., 228., 44.),
            "Export settings",
            false,
        );
        self.button(
            p,
            PIC_RESET,
            Rect::new(x + 966., y + 287., 260., 44.),
            "Restore defaults",
            false,
        );
        if count == 0 {
            label(
                p,
                "No saved presets yet. Save your current settings or import a TOML file.",
                x + 48.,
                y + 422.,
                18.,
                SUB,
            );
        }
        for row in 0..PIC_ROWS {
            let Some(item) = self.presets.get(start + row) else {
                break;
            };
            let active = item.name == current;
            let top = y + 355. + row as f32 * 61.;
            let id = PIC_FIRST + 4 * row as u32;
            let text = fit(p, &item.name, 540., 18.);
            label(
                p,
                &text,
                x + 56.,
                top + 30.,
                18.,
                if active { CYAN } else { WHITE },
            );
            for (j, caption) in [
                if active { "Active" } else { "Apply" },
                "Overwrite",
                "Rename",
                "Delete",
            ]
            .iter()
            .enumerate()
            {
                self.button(
                    p,
                    id + j as u32,
                    Rect::new(x + 620. + j as f32 * 154., top, 144., 42.),
                    caption,
                    active && j == 0,
                );
            }
        }
        if self.pictures.page > 0 {
            self.button(
                p,
                PIC_PREV,
                Rect::new(x + 48., y + 674., 128., 40.),
                "Previous",
                false,
            );
        }
        if start + PIC_ROWS < self.presets.len() {
            self.button(
                p,
                PIC_NEXT,
                Rect::new(x + 194., y + 674., 128., 40.),
                "Next",
                false,
            );
        }
        label(
            p,
            "Changes are saved automatically. Switch presets with the game closed, then launch to apply.",
            x + 406.,
            y + 701.,
            17.,
            AMBER,
        );
    }
}
