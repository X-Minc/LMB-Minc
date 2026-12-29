use super::{
    paint::{AMBER, CYAN, LIST_X, PANEL, SIDE_W, SIDE_X, SUB, WHITE, boxy, fit, label},
    *,
};
use mods::{
    ModInventory, ModKind,
    router::{Change, ImportPlan},
};

const ROWS: usize = 9;

#[derive(Debug)]
pub(super) struct Review {
    plan: Option<Box<ImportPlan>>,
    backup: Option<PathBuf>,
    page: usize,
    counts: String,
    lines: Vec<(&'static str, String)>,
}

#[derive(Default)]
pub(super) struct Loaders {
    vise: bool,
    luau: bool,
    vfs: bool,
    reshade: bool,
}

impl Loaders {
    pub(super) fn detect(inv: &ModInventory) -> Self {
        let has = |name: &str| {
            inv.mods.iter().any(|m| {
                m.enabled && m.name.eq_ignore_ascii_case(name) && m.display_dir == "bin\\plugins\\"
            })
        };
        Self {
            vise: inv.vise_active(),
            luau: has("vise-luau.asi"),
            vfs: has("vise-vfs.asi"),
            reshade: inv.has_reshade,
        }
    }

    pub(super) fn missing(&self, kind: ModKind) -> Option<&'static str> {
        match kind {
            ModKind::LuauScript | ModKind::AsiPlugin | ModKind::Trainer | ModKind::StreamAsset
                if !self.vise =>
            {
                Some("VISE inactive")
            }
            ModKind::LuauScript if !self.luau => Some("VISE Luau inactive"),
            ModKind::StreamAsset if !self.vfs => Some("VISE VFS inactive"),
            ModKind::VisualAddon if !self.reshade => Some("ReShade inactive"),
            _ => None,
        }
    }
}

impl Review {
    pub(super) fn new(plan: Box<ImportPlan>, inv: &ModInventory) -> Self {
        let mut loaders = Loaders::detect(inv);
        loaders.reshade |= plan.includes_reshade;
        loaders.vise |= plan.summary.vise_installed_version.is_some();
        let mut counts = [0usize; 3];
        for file in &plan.files {
            counts[match file.change {
                Change::New => 0,
                Change::Replace => 1,
                Change::Identical => 2,
            }] += 1;
            let key = file
                .rel
                .to_string_lossy()
                .replace('\\', "/")
                .to_ascii_lowercase();
            match key.as_str() {
                "bin/plugins/vise-luau.asi" => loaders.luau = true,
                "bin/plugins/vise-vfs.asi" => loaders.vfs = true,
                _ => {}
            }
        }
        let mut lines = vec![];
        for item in &plan.summary.installed {
            if let Some(msg) = loaders.missing(item.kind) {
                let warning = ("Dependency", msg.to_owned());
                if !lines.contains(&warning) {
                    lines.push(warning);
                }
            }
        }
        lines.extend(plan.summary.warnings.iter().map(|w| ("Notice", w.clone())));
        let counts = format!(
            "New {}    Replace {}    Unchanged {}    Notices {}",
            counts[0],
            counts[1],
            counts[2],
            lines.len()
        );
        for file in &plan.files {
            let status = match file.change {
                Change::New => "New file",
                Change::Replace => "Replace file",
                Change::Identical => "Unchanged",
            };
            lines.push((status, file.rel.display().to_string()));
        }
        Self {
            plan: Some(plan),
            backup: None,
            page: 0,
            counts,
            lines,
        }
    }

    fn pages(&self) -> usize {
        self.lines.len().div_ceil(ROWS).max(1)
    }
}

impl AppState {
    pub(super) fn review_action(&mut self, id: u32) -> Result<Action> {
        ensure!(self.task.is_none(), "Wait for the current operation");
        if id == MOD_CONFIRM {
            ensure!(self.writable(), "Read only");
        }
        let Some(review) = self.mod_review.as_mut() else {
            return Ok(Action::None);
        };
        match id {
            MOD_CANCEL => {
                self.mod_review = None;
                self.focus = MOD_ADD;
                self.scroll = 0.;
            }
            MOD_PREV => review.page = review.page.saturating_sub(1),
            MOD_NEXT => review.page = (review.page + 1).min(review.pages() - 1),
            MOD_BACKUP => {
                if let Some(path) = review.backup.clone() {
                    return Ok(Action::Open(path));
                }
            }
            MOD_CONFIRM => {
                let cfg = self.cfg.clone();
                let mut report = self.mod_review.take().unwrap();
                let plan = report.plan.take().context("Import finished")?;
                report.page = 0;
                self.start("Importing mods", move |_| {
                    report.backup = plan.install(&cfg)?.backup;
                    Ok(Job::ModsImported(report))
                })?;
            }
            _ => {}
        }
        Ok(Action::None)
    }

    pub(super) fn paint_review(&mut self, p: &mut Painter, x: f32, y: f32) {
        let review = self.mod_review.as_ref().unwrap();
        self.scroll_max = 0.;
        let left = x + LIST_X;
        let width = SIDE_X + SIDE_W - LIST_X;
        let pending = review.plan.is_some();
        let backup = review.backup.is_some();
        let page = review.page;
        let pages = review.pages();
        let can_install = pending
            && review
                .plan
                .as_ref()
                .is_some_and(|plan| !plan.files.is_empty());
        boxy(
            p,
            Rect::new(left, y + 92., width, 582.),
            PANEL.with_alpha(240),
        );
        label(
            p,
            if pending {
                "Review mod import"
            } else {
                "Mod import complete"
            },
            left + 22.,
            y + 132.,
            23.,
            WHITE,
        );
        label(p, &review.counts, left + 22., y + 171., 18., CYAN);
        let note = if pending {
            "Check paths before installing. Existing files will be backed up. Missing loaders can be installed later."
        } else if backup {
            "Previous files are in mod-backups. Keep the backup until you have tested the mods."
        } else {
            "Review the results below. Check loader status before starting the game."
        };
        label(p, note, left + 22., y + 205., 16.5, SUB);
        for (i, (key, text)) in review.lines.iter().skip(page * ROWS).take(ROWS).enumerate() {
            let line_y = y + 253. + i as f32 * 48.;
            let color = match *key {
                "New file" => CYAN,
                "Unchanged" => SUB,
                _ => AMBER,
            };
            let title = match (*key, pending) {
                ("New file", false) => "Added",
                ("Replace file", false) => "Replaced",
                _ => *key,
            };
            label(p, title, left + 22., line_y, 17., color);
            let text = fit(p, text, width - 210., 17.);
            label(p, &text, left + 178., line_y, 17., WHITE);
        }
        let top = y + 696.;
        if page > 0 {
            self.button(
                p,
                MOD_PREV,
                Rect::new(left, top, 128., 42.),
                "Previous",
                false,
            );
        }
        label(
            p,
            &format!("{} / {}", page + 1, pages),
            left + 152.,
            top + 28.,
            17.,
            SUB,
        );
        if page + 1 < pages {
            self.button(
                p,
                MOD_NEXT,
                Rect::new(left + 270., top, 128., 42.),
                "Next page",
                false,
            );
        }
        if backup {
            self.button(
                p,
                MOD_BACKUP,
                Rect::new(left + width - 424., top, 222., 42.),
                "Open import backup",
                false,
            );
        }
        if can_install {
            self.button(
                p,
                MOD_CONFIRM,
                Rect::new(left + width - 424., top, 222., 42.),
                "Confirm installation",
                true,
            );
        }
        self.button(
            p,
            MOD_CANCEL,
            Rect::new(left + width - 184., top, 184., 42.),
            if pending {
                "Cancel import"
            } else {
                "Back to mods"
            },
            !pending,
        );
    }
}
