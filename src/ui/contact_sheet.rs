//! Contact sheet dialog UI.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Instant;

use eframe::egui;
use egui::{Key, RichText};

use crate::ImageBrowser;
use crate::contact_sheet::{self, ContactSheetJob, ContactSheetSpec};
use crate::export::{self, ExportFormat};
use crate::paths::{display_path, io_path, normalize_path};
use crate::ui::export_dialog::{
    ExportSaveAction, export_open_allowed, export_save_action, with_export_extension,
};
use crate::ui::tokens::pal;

#[derive(Clone, Debug)]
pub(crate) struct ContactSheetDialog {
    pub(crate) paths: Vec<PathBuf>,
    pub(crate) base_dir: PathBuf,
    pub(crate) columns: u32,
    pub(crate) cell_width: u32,
    pub(crate) gap: u32,
    pub(crate) show_names: bool,
    pub(crate) format: ExportFormat,
    pub(crate) quality: u8,
    pub(crate) dest_input: String,
    pub(crate) error: Option<String>,
    pub(crate) confirm_overwrite: bool,
}

pub(crate) fn contact_sheet_base_dest_conflict(dest: &Path, sources: &[PathBuf]) -> bool {
    let dest_key = path_key(dest);
    sources.iter().any(|source| path_key(source) == dest_key)
}

fn path_key(path: &Path) -> String {
    let norm = normalize_path(path);
    let s = norm.to_string_lossy().replace('\\', "/");
    #[cfg(any(windows, target_os = "macos"))]
    let s = s.to_lowercase();
    s.trim_end_matches('/').to_string()
}

impl ContactSheetDialog {
    pub(crate) fn new(paths: Vec<PathBuf>, base_dir: PathBuf) -> Self {
        let spec = contact_sheet::contact_sheet_spec_default();
        let dest_input = format!("contact_sheet.{}", spec.format.extension());
        Self {
            paths,
            base_dir,
            columns: spec.columns,
            cell_width: spec.cell_width,
            gap: spec.gap,
            show_names: spec.show_names,
            format: spec.format,
            quality: spec.quality,
            dest_input,
            error: None,
            confirm_overwrite: false,
        }
    }

    pub(crate) fn spec(&self) -> ContactSheetSpec {
        ContactSheetSpec {
            columns: self.columns,
            cell_width: self.cell_width,
            gap: self.gap,
            show_names: self.show_names,
            format: self.format,
            quality: self.quality,
        }
    }

    pub(crate) fn change_format(&mut self, format: ExportFormat) {
        self.format = format;
        self.dest_input = with_export_extension(&self.dest_input, format);
        self.error = None;
        self.confirm_overwrite = false;
    }

    pub(crate) fn build_job(&self) -> Result<ContactSheetJob, String> {
        let spec = self.spec();
        contact_sheet::contact_sheet_layout(self.paths.len(), &spec)?;
        let dest = export::resolve_destination(&self.base_dir, &self.dest_input, self.format)?;
        if contact_sheet_base_dest_conflict(&dest, &self.paths) {
            return Err(crate::i18n::t("输出文件名不能与源图片相同"));
        }
        Ok(ContactSheetJob {
            paths: self.paths.clone(),
            dest,
            spec,
        })
    }
}

impl ImageBrowser {
    pub(crate) fn open_contact_sheet_dialog(&mut self, _ctx: &egui::Context) {
        if !export_open_allowed(self.export_running) {
            self.toast = Some((crate::i18n::t("正在导出，请稍候"), Instant::now()));
            return;
        }
        let selected: HashSet<PathBuf> = if self.selection_multi.is_empty() {
            self.selected.iter().cloned().collect()
        } else {
            self.selection_multi.clone()
        };
        let files = self.filtered_files();
        let paths = contact_sheet::contact_sheet_sources(&files, &selected);
        if paths.is_empty() {
            self.toast = Some((crate::i18n::t("没有可导出的图片"), Instant::now()));
            return;
        }
        let base = match contact_sheet::select_contact_sheet_base(&self.current_dir, &paths) {
            Ok(base) => base,
            Err(e) => {
                self.toast = Some((e, Instant::now()));
                return;
            }
        };
        self.contact_sheet_dialog = Some(ContactSheetDialog::new(paths, base));
    }

    pub(crate) fn submit_contact_sheet_job(&mut self, job: ContactSheetJob, ctx: &egui::Context) {
        if self.export_running {
            return;
        }
        if let Some(d) = self.contact_sheet_dialog.as_mut() {
            d.error = None;
        }
        self.export_running = true;
        if self
            .export_tx
            .send(export::ExportTask::ContactSheet(job))
            .is_err()
        {
            self.export_running = false;
            if let Some(d) = self.contact_sheet_dialog.as_mut() {
                d.error = Some(crate::i18n::tf(
                    "导出写入失败：{}",
                    &["export worker unavailable"],
                ));
            }
        }
        ctx.request_repaint();
    }

    pub(crate) fn draw_contact_sheet_dialog(&mut self, ctx: &egui::Context) {
        if self.contact_sheet_dialog.is_none() {
            return;
        }
        let running = self.export_running;
        let mut close = false;
        let mut submit: Option<ContactSheetJob> = None;
        if let Some(d) = self.contact_sheet_dialog.as_mut() {
            egui::Modal::new(egui::Id::unique("contact_sheet_dialog")).show(ctx, |ui| {
                ui.label(RichText::new(crate::i18n::t("导出联系表")).strong());
                ui.add_space(6.0);
                if !running && ui.input(|i| i.key_pressed(Key::Escape)) {
                    close = true;
                }
                let mut changed = false;
                ui.add_enabled_ui(!running, |ui| {
                    ui.label(crate::i18n::tf(
                        "将使用 {} 张图片",
                        &[&d.paths.len().to_string()],
                    ));
                    ui.label(crate::i18n::tf(
                        "基础目录：{}",
                        &[&display_path(&d.base_dir)],
                    ));
                    egui::ScrollArea::vertical()
                        .id_salt("contact_sheet_order")
                        .max_height(120.0)
                        .show(ui, |ui| {
                            for (index, path) in d.paths.iter().enumerate() {
                                let name = path.file_name().unwrap_or_default().to_string_lossy();
                                ui.label(format!("{}. {}", index + 1, name))
                                    .on_hover_text(display_path(path));
                            }
                        });
                    ui.horizontal(|ui| {
                        ui.label(crate::i18n::t("列数"));
                        changed |= ui
                            .add(egui::DragValue::new(&mut d.columns).range(1..=10))
                            .changed();
                        ui.label(crate::i18n::t("缩略图宽度"));
                        changed |= ui
                            .add(egui::DragValue::new(&mut d.cell_width).range(80..=640))
                            .changed();
                        ui.label(crate::i18n::t("间距"));
                        changed |= ui
                            .add(egui::DragValue::new(&mut d.gap).range(0..=64))
                            .changed();
                    });
                    changed |= ui
                        .checkbox(&mut d.show_names, crate::i18n::t("显示文件名"))
                        .changed();
                    ui.horizontal(|ui| {
                        ui.label(crate::i18n::t("格式"));
                        for (label, format) in
                            [("JPEG", ExportFormat::Jpeg), ("PNG", ExportFormat::Png)]
                        {
                            if ui.selectable_label(d.format == format, label).clicked()
                                && d.format != format
                            {
                                d.change_format(format);
                                changed = true;
                            }
                        }
                    });
                    if d.format == ExportFormat::Jpeg {
                        ui.horizontal(|ui| {
                            ui.label(crate::i18n::t("JPEG 质量"));
                            changed |= ui.add(egui::Slider::new(&mut d.quality, 1..=100)).changed();
                        });
                    }
                    ui.horizontal(|ui| {
                        ui.label(crate::i18n::t("输出文件"));
                        changed |= ui
                            .add(egui::TextEdit::singleline(&mut d.dest_input).desired_width(340.0))
                            .changed();
                    });
                });
                if changed {
                    d.error = None;
                    d.confirm_overwrite = false;
                }
                let validation = d.build_job();
                if let Err(err) = &validation {
                    ui.label(RichText::new(err).color(pal().danger));
                } else if let Some(err) = &d.error {
                    ui.label(RichText::new(err).color(pal().danger));
                }
                if running {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(crate::i18n::t("正在导出…"));
                    });
                }
                ui.horizontal(|ui| {
                    let label = if d.confirm_overwrite {
                        crate::i18n::t("覆盖并保存")
                    } else {
                        crate::i18n::t("保存")
                    };
                    if ui
                        .add_enabled(!running && validation.is_ok(), egui::Button::new(label))
                        .clicked()
                    {
                        match d.build_job() {
                            Err(e) => {
                                d.error = Some(e);
                                d.confirm_overwrite = false;
                            }
                            Ok(job) => {
                                let exists = std::fs::symlink_metadata(io_path(&job.dest)).is_ok();
                                match export_save_action(exists, d.confirm_overwrite) {
                                    ExportSaveAction::NeedConfirm => {
                                        d.confirm_overwrite = true;
                                        d.error = Some(crate::i18n::tf(
                                            "目标文件已存在，再次点击保存将覆盖：{}",
                                            &[&display_path(&job.dest)],
                                        ));
                                    }
                                    ExportSaveAction::Save => {
                                        d.error = None;
                                        submit = Some(job);
                                    }
                                }
                            }
                        }
                    }
                    if ui
                        .add_enabled(!running, egui::Button::new(crate::i18n::t("取消")))
                        .clicked()
                    {
                        close = true;
                    }
                });
            });
        }
        if close {
            self.contact_sheet_dialog = None;
        }
        if let Some(job) = submit {
            self.submit_contact_sheet_job(job, ctx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::ExportFormat;

    #[test]
    fn contact_sheet_dialog_defaults_and_build_job() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.jpg");
        let b = dir.path().join("b.jpg");
        std::fs::write(&a, b"x").unwrap();
        std::fs::write(&b, b"y").unwrap();
        let mut d = ContactSheetDialog::new(vec![a.clone(), b.clone()], dir.path().to_path_buf());
        assert_eq!(d.columns, 4);
        assert_eq!(d.cell_width, 240);
        assert_eq!(d.gap, 16);
        assert!(d.show_names);
        assert_eq!(d.format, ExportFormat::Jpeg);
        assert_eq!(d.dest_input, "contact_sheet.jpg");
        let job = d.build_job().unwrap();
        assert_eq!(job.dest, dir.path().join("contact_sheet.jpg"));
        assert_eq!(job.paths.len(), 2);
        d.change_format(ExportFormat::Png);
        assert_eq!(d.dest_input, "contact_sheet.png");
        d.columns = 0;
        assert!(d.build_job().is_err());
        d.columns = 4;
        d.cell_width = 9999;
        assert!(d.build_job().is_err());
        d.cell_width = 240;
        d.dest_input = "a.jpg".into();
        d.format = ExportFormat::Jpeg;
        assert!(d.build_job().is_err());
    }

    #[test]
    fn contact_sheet_distinguishes_duplicate_source_target() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.jpg");
        let b = dir.path().join("b.jpg");
        assert!(!contact_sheet_base_dest_conflict(
            &dir.path().join("out.jpg"),
            &[a.clone(), b.clone()]
        ));
        assert!(contact_sheet_base_dest_conflict(
            &a,
            &[a.clone(), b.clone()]
        ));
    }
}
