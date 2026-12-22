//! Batch rename dialog UI.

use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Instant;

use eframe::egui;
use egui::{Align2, Key, RichText};

use crate::ImageBrowser;
use crate::batch_rename::{
    BatchRenamePlan, batch_rename_candidates, execute_batch_rename, plan_batch_rename,
};
use crate::ui::tokens::{font_px, pal};

pub(crate) struct BatchRenameUi {
    pub(crate) paths: Vec<PathBuf>,
    pub(crate) template: String,
    pub(crate) start: String,
    pub(crate) step: String,
    pub(crate) plan: Result<BatchRenamePlan, String>,
}

impl BatchRenameUi {
    pub(crate) fn new(paths: Vec<PathBuf>) -> Self {
        let mut ui = Self {
            paths,
            template: "{name}_{n:3}".into(),
            start: "1".into(),
            step: "1".into(),
            plan: Err(String::new()),
        };
        ui.recompute();
        ui
    }

    pub(crate) fn recompute(&mut self) {
        let start = match self.start.trim().parse::<u32>() {
            Ok(v) => v,
            Err(_) => {
                self.plan = Err(crate::i18n::t("起始序号必须为非负整数"));
                return;
            }
        };
        let step = match self.step.trim().parse::<u32>() {
            Ok(v) if v > 0 => v,
            _ => {
                self.plan = Err(crate::i18n::t("步长必须为正整数"));
                return;
            }
        };
        self.plan = plan_batch_rename(&self.paths, &self.template, start, step);
    }
}

impl ImageBrowser {
    pub(crate) fn open_batch_rename_dialog(&mut self, _ctx: &egui::Context) {
        let selected: HashSet<PathBuf> = if self.selection_multi.is_empty() {
            self.selected.iter().cloned().collect()
        } else {
            self.selection_multi.clone()
        };
        let files = self.filtered_files();
        let paths = batch_rename_candidates(&files, &selected);
        if paths.is_empty() {
            self.toast = Some((crate::i18n::t("仅支持本地文件"), Instant::now()));
            return;
        }
        self.batch_rename = Some(BatchRenameUi::new(paths));
    }

    pub(crate) fn draw_batch_rename_dialog(&mut self, ctx: &egui::Context) {
        if self.batch_rename.is_none() {
            return;
        }
        let mut changed = false;
        let mut apply = false;
        let mut cancel = false;
        if let Some(state) = self.batch_rename.as_mut() {
            let title = crate::i18n::t("批量重命名");
            egui::Window::new(title)
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.label(crate::i18n::tf(
                        "已选择 {} 个文件",
                        &[&state.paths.len().to_string()],
                    ));
                    ui.horizontal(|ui| {
                        ui.label(crate::i18n::t("模板"));
                        changed |= ui
                            .add(
                                egui::TextEdit::singleline(&mut state.template)
                                    .hint_text("{name}_{n:3}")
                                    .desired_width(220.0),
                            )
                            .changed();
                        changed |= ui
                            .add(
                                egui::TextEdit::singleline(&mut state.start)
                                    .hint_text(crate::i18n::t("起始序号"))
                                    .desired_width(60.0),
                            )
                            .changed();
                        changed |= ui
                            .add(
                                egui::TextEdit::singleline(&mut state.step)
                                    .hint_text(crate::i18n::t("步长"))
                                    .desired_width(60.0),
                            )
                            .changed();
                    });
                    ui.label(
                        RichText::new(crate::i18n::t(
                            "占位符：{name} 原文件名，{n} 序号，{n:3} 补零序号",
                        ))
                        .size(font_px(11.5))
                        .color(pal().text_muted),
                    );
                    if ui.input(|i| i.key_pressed(Key::Escape)) {
                        cancel = true;
                    }
                    match &state.plan {
                        Ok(plan) => {
                            if plan.unchanged > 0 {
                                ui.label(
                                    RichText::new(crate::i18n::tf(
                                        "{} 项名称未变化（将跳过）",
                                        &[&plan.unchanged.to_string()],
                                    ))
                                    .size(font_px(11.5))
                                    .color(pal().text_2),
                                );
                            }
                            egui::ScrollArea::vertical()
                                .id_salt("batch_rename_preview")
                                .max_height(240.0)
                                .show(ui, |ui| {
                                    for (src, dst) in &plan.operations {
                                        let s =
                                            src.file_name().unwrap_or_default().to_string_lossy();
                                        let d =
                                            dst.file_name().unwrap_or_default().to_string_lossy();
                                        ui.label(format!("{}  →  {}", s, d));
                                    }
                                });
                            ui.horizontal(|ui| {
                                if ui
                                    .add_enabled(
                                        !plan.operations.is_empty(),
                                        egui::Button::new(crate::i18n::t("重命名")),
                                    )
                                    .clicked()
                                {
                                    apply = true;
                                }
                                if ui.button(crate::i18n::t("取消")).clicked() {
                                    cancel = true;
                                }
                            });
                        }
                        Err(err) => {
                            ui.label(RichText::new(err).color(pal().danger));
                            ui.horizontal(|ui| {
                                if ui.button(crate::i18n::t("取消")).clicked() {
                                    cancel = true;
                                }
                            });
                        }
                    }
                });
        }
        if changed && let Some(state) = self.batch_rename.as_mut() {
            state.recompute();
        }
        if cancel {
            self.batch_rename = None;
        }
        if apply && let Some(state) = self.batch_rename.take() {
            let BatchRenameUi {
                paths,
                template,
                start,
                step,
                plan,
            } = state;
            match plan {
                Ok(plan) => {
                    let sources: Vec<PathBuf> =
                        plan.operations.iter().map(|(src, _)| src.clone()).collect();
                    let unchanged = plan.unchanged;
                    match execute_batch_rename(&plan) {
                        Ok(renamed) => {
                            for p in &sources {
                                self.forget_thumb(p);
                            }
                            self.refresh_dir();
                            let msg = if unchanged > 0 {
                                crate::i18n::tf(
                                    "已重命名 {} 项，跳过 {} 项",
                                    &[&renamed.to_string(), &unchanged.to_string()],
                                )
                            } else {
                                crate::i18n::tf("已重命名 {} 项", &[&renamed.to_string()])
                            };
                            self.toast = Some((msg, Instant::now()));
                        }
                        Err(e) => {
                            self.batch_rename = Some(BatchRenameUi {
                                paths,
                                template,
                                start,
                                step,
                                plan: Err(e),
                            });
                        }
                    }
                }
                Err(e) => {
                    self.batch_rename = Some(BatchRenameUi {
                        paths,
                        template,
                        start,
                        step,
                        plan: Err(e),
                    });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_rename_ui_defaults_produce_preview() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.jpg");
        let b = dir.path().join("b.jpg");
        std::fs::write(&a, b"a").unwrap();
        std::fs::write(&b, b"b").unwrap();
        let ui = BatchRenameUi::new(vec![a.clone(), b.clone()]);
        assert_eq!(ui.template, "{name}_{n:3}");
        let plan = ui.plan.as_ref().unwrap();
        assert_eq!(plan.operations.len(), 2);
        assert_eq!(plan.operations[0].1.file_name().unwrap(), "a_001.jpg");
        assert_eq!(plan.operations[1].1.file_name().unwrap(), "b_002.jpg");
    }

    #[test]
    fn batch_rename_ui_shows_validation_error() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.jpg");
        std::fs::write(&a, b"a").unwrap();
        let mut ui = BatchRenameUi::new(vec![a]);
        ui.template = "CON".into();
        ui.recompute();
        assert!(ui.plan.is_err());
    }
}
