//! Export dialog UI.

use std::path::{Path, PathBuf};

use eframe::egui;
use egui::{Key, RichText};

use crate::ImageBrowser;
use crate::export::{
    self, ExportFormat, ExportJob, ExportSpec, ResizeFilter, ResizeSpec, TransformSpec,
};
use crate::paths::{display_path, io_path};
use crate::ui::tokens::pal;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExportDialogMode {
    SaveAs,
    Resize,
}

#[derive(Clone, Debug)]
pub(crate) struct ExportDialog {
    pub(crate) mode: ExportDialogMode,
    pub(crate) source: PathBuf,
    pub(crate) dest_input: String,
    pub(crate) format: ExportFormat,
    pub(crate) quality: u8,
    pub(crate) transform: TransformSpec,
    pub(crate) apply_transform: bool,
    pub(crate) resize_enabled: bool,
    pub(crate) resize_width: String,
    pub(crate) resize_height: String,
    pub(crate) keep_aspect: bool,
    pub(crate) filter: ResizeFilter,
    pub(crate) crop: Option<export::CropRect>,
    pub(crate) error: Option<String>,
    pub(crate) confirm_overwrite: bool,
    pub(crate) source_dims: Option<(u32, u32)>,
}

pub(crate) enum ExportSaveAction {
    Save,
    NeedConfirm,
}

pub(crate) fn export_open_allowed(export_running: bool) -> bool {
    !export_running
}

pub(crate) fn transform_summary(transform: TransformSpec) -> String {
    let mut parts: Vec<String> = Vec::new();
    let rotation = transform.rotation % 4;
    if rotation != 0 {
        let degrees = (rotation * 90).to_string();
        parts.push(crate::i18n::tf("旋转 {}°", &[&degrees]));
    }
    if transform.flip_h {
        parts.push(crate::i18n::t("水平翻转"));
    }
    if transform.flip_v {
        parts.push(crate::i18n::t("垂直翻转"));
    }
    if parts.is_empty() {
        crate::i18n::t("无")
    } else {
        parts.join(" · ")
    }
}

pub(crate) fn export_save_action(dest_exists: bool, confirmed: bool) -> ExportSaveAction {
    if dest_exists && !confirmed {
        ExportSaveAction::NeedConfirm
    } else {
        ExportSaveAction::Save
    }
}

pub(crate) fn with_export_extension(input: &str, format: ExportFormat) -> String {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return input.to_string();
    }
    let path = Path::new(trimmed);
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
    {
        Some(ext) if ExportFormat::from_extension(&ext).is_some() => {
            let mut next = path.to_path_buf();
            next.set_extension(format.extension());
            next.to_string_lossy().to_string()
        }
        Some(_) => input.to_string(),
        None => format!("{trimmed}.{}", format.extension()),
    }
}

pub(crate) fn reference_dims(
    source_dims: Option<(u32, u32)>,
    transform: TransformSpec,
    crop: Option<export::CropRect>,
) -> Option<(u32, u32)> {
    if let Some(crop) = crop {
        return Some((crop.w, crop.h));
    }
    let (w, h) = source_dims?;
    if transform.rotation % 2 == 1 {
        Some((h, w))
    } else {
        Some((w, h))
    }
}

fn parse_dim(input: &str) -> Result<u32, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Ok(0);
    }
    trimmed
        .parse::<u32>()
        .map_err(|_| crate::i18n::t("宽度和高度必须为有效数字"))
}

impl ExportDialog {
    fn new_internal(
        mode: ExportDialogMode,
        source: PathBuf,
        transform: TransformSpec,
        format: ExportFormat,
        source_dims: Option<(u32, u32)>,
    ) -> Self {
        let default_dest = export::default_export_destination(&source, format);
        let dest_input = default_dest
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "image_edited".to_string());
        let dims = reference_dims(source_dims, transform, None);
        let (w, h) = match dims {
            Some((w, h)) => (w.to_string(), h.to_string()),
            None => (String::new(), String::new()),
        };
        Self {
            mode,
            source,
            dest_input,
            format,
            quality: 90,
            transform,
            apply_transform: !transform.is_identity(),
            resize_enabled: mode == ExportDialogMode::Resize,
            resize_width: w,
            resize_height: h,
            keep_aspect: true,
            filter: ResizeFilter::Triangle,
            crop: None,
            error: None,
            confirm_overwrite: false,
            source_dims,
        }
    }

    pub(crate) fn new_save_as(
        source: PathBuf,
        transform: TransformSpec,
        format: ExportFormat,
        source_dims: Option<(u32, u32)>,
    ) -> Self {
        Self::new_internal(
            ExportDialogMode::SaveAs,
            source,
            transform,
            format,
            source_dims,
        )
    }

    pub(crate) fn new_resize(
        source: PathBuf,
        transform: TransformSpec,
        format: ExportFormat,
        source_dims: Option<(u32, u32)>,
    ) -> Self {
        Self::new_internal(
            ExportDialogMode::Resize,
            source,
            transform,
            format,
            source_dims,
        )
    }

    pub(crate) fn change_format(&mut self, format: ExportFormat) {
        self.format = format;
        self.dest_input = with_export_extension(&self.dest_input, format);
        self.error = None;
        self.confirm_overwrite = false;
    }

    pub(crate) fn set_crop(&mut self, crop: Option<export::CropRect>) {
        self.crop = crop;
        if let Some((w, h)) = reference_dims(self.source_dims, self.transform, crop) {
            self.resize_width = w.to_string();
            self.resize_height = h.to_string();
        }
        self.error = None;
        self.confirm_overwrite = false;
    }

    pub(crate) fn preview_output_dims(&self) -> Result<Option<(u32, u32)>, String> {
        let job = self.build_job()?;
        let base = reference_dims(self.source_dims, job.spec.transform, self.crop);
        match (&job.spec.resize, base) {
            (Some(resize), Some((w, h))) => export::resize_dimensions(w, h, resize).map(Some),
            (Some(_), None) => Ok(None),
            (None, dims) => Ok(dims),
        }
    }

    pub(crate) fn build_job(&self) -> Result<ExportJob, String> {
        let transform = if self.crop.is_some() || self.apply_transform {
            self.transform
        } else {
            TransformSpec::default()
        };
        let resize = if self.resize_enabled {
            let width = parse_dim(&self.resize_width)?;
            let height = parse_dim(&self.resize_height)?;
            let spec = ResizeSpec {
                width,
                height,
                keep_aspect: self.keep_aspect,
                filter: self.filter,
            };
            if let Some((rw, rh)) = reference_dims(self.source_dims, transform, self.crop) {
                export::resize_dimensions(rw, rh, &spec)?;
            } else if (self.keep_aspect && width == 0 && height == 0)
                || (!self.keep_aspect && (width == 0 || height == 0))
            {
                return Err(crate::i18n::t("目标宽度或高度必须大于 0"));
            }
            Some(spec)
        } else {
            None
        };
        let dest = export::resolve_export_destination(&self.source, &self.dest_input, self.format)?;
        Ok(ExportJob {
            source: self.source.clone(),
            dest,
            spec: ExportSpec {
                format: self.format,
                quality: self.quality.clamp(1, 100),
                transform,
                crop: self.crop,
                resize,
            },
        })
    }
}

fn filter_label(filter: ResizeFilter) -> String {
    match filter {
        ResizeFilter::Nearest => crate::i18n::t("最近邻"),
        ResizeFilter::Triangle => crate::i18n::t("双线性"),
        ResizeFilter::CatmullRom => crate::i18n::t("双三次"),
        ResizeFilter::Lanczos3 => "Lanczos".to_string(),
    }
}

impl ImageBrowser {
    pub(crate) fn open_export_save_dialog(&mut self, _ctx: &egui::Context) {
        if !export_open_allowed(self.export_running) {
            self.toast = Some((
                crate::i18n::t("正在导出，请稍候"),
                std::time::Instant::now(),
            ));
            return;
        }
        let Some(path) = self.view_image.clone() else {
            return;
        };
        if !export::is_exportable_source(&path) {
            self.toast = Some((
                crate::i18n::t("仅支持本地静态图片"),
                std::time::Instant::now(),
            ));
            return;
        }
        let dims = self
            .full
            .as_ref()
            .filter(|d| d.path == path)
            .map(|d| (d.width as u32, d.height as u32))
            .or_else(|| crate::decode::oriented_dimensions(&path));
        let format = ExportFormat::from_path(&path).unwrap_or(ExportFormat::Png);
        let transform = TransformSpec {
            rotation: self.rotation % 4,
            flip_h: self.flip_h,
            flip_v: self.flip_v,
        };
        self.export_dialog = Some(ExportDialog::new_save_as(path, transform, format, dims));
    }

    pub(crate) fn open_export_resize_dialog(&mut self, _ctx: &egui::Context) {
        if !export_open_allowed(self.export_running) {
            self.toast = Some((
                crate::i18n::t("正在导出，请稍候"),
                std::time::Instant::now(),
            ));
            return;
        }
        let Some(path) = self.view_image.clone() else {
            return;
        };
        if !export::is_exportable_source(&path) {
            self.toast = Some((
                crate::i18n::t("仅支持本地静态图片"),
                std::time::Instant::now(),
            ));
            return;
        }
        let dims = self
            .full
            .as_ref()
            .filter(|d| d.path == path)
            .map(|d| (d.width as u32, d.height as u32))
            .or_else(|| crate::decode::oriented_dimensions(&path));
        let format = ExportFormat::from_path(&path).unwrap_or(ExportFormat::Png);
        let transform = TransformSpec {
            rotation: self.rotation % 4,
            flip_h: self.flip_h,
            flip_v: self.flip_v,
        };
        self.export_dialog = Some(ExportDialog::new_resize(path, transform, format, dims));
    }

    pub(crate) fn open_export_dialog_for(
        &mut self,
        source: PathBuf,
        mode: ExportDialogMode,
        dims: Option<(u32, u32)>,
    ) {
        if !export_open_allowed(self.export_running) {
            self.toast = Some((
                crate::i18n::t("正在导出，请稍候"),
                std::time::Instant::now(),
            ));
            return;
        }
        if !export::is_exportable_source(&source) {
            self.toast = Some((
                crate::i18n::t("仅支持本地静态图片"),
                std::time::Instant::now(),
            ));
            return;
        }
        let format = ExportFormat::from_path(&source).unwrap_or(ExportFormat::Png);
        let dialog = match mode {
            ExportDialogMode::SaveAs => {
                ExportDialog::new_save_as(source, TransformSpec::default(), format, dims)
            }
            ExportDialogMode::Resize => {
                ExportDialog::new_resize(source, TransformSpec::default(), format, dims)
            }
        };
        self.export_dialog = Some(dialog);
    }

    pub(crate) fn submit_export_job(&mut self, job: ExportJob, ctx: &egui::Context) {
        if self.export_running {
            return;
        }
        if let Some(d) = self.export_dialog.as_mut() {
            d.error = None;
        }
        self.export_running = true;
        if self.export_tx.send(export::ExportTask::Image(job)).is_err() {
            self.export_running = false;
            if let Some(d) = self.export_dialog.as_mut() {
                d.error = Some(crate::i18n::tf(
                    "导出写入失败：{}",
                    &[&crate::i18n::t("导出后台任务不可用")],
                ));
            }
        }
        ctx.request_repaint();
    }

    pub(crate) fn draw_export_dialog(&mut self, ctx: &egui::Context) {
        if self.export_dialog.is_none() {
            return;
        }
        let running = self.export_running;
        let mut close = false;
        let mut submit: Option<ExportJob> = None;
        if let Some(d) = self.export_dialog.as_mut() {
            let title = match d.mode {
                ExportDialogMode::SaveAs => crate::i18n::t("另存为"),
                ExportDialogMode::Resize => crate::i18n::t("调整尺寸"),
            };
            egui::Modal::new(egui::Id::unique("export_dialog")).show(ctx, |ui| {
                ui.label(RichText::new(&title).strong());
                ui.add_space(6.0);
                if !running && ui.input(|i| i.key_pressed(Key::Escape)) {
                    close = true;
                }
                let mut changed = false;
                ui.add_enabled_ui(!running, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(crate::i18n::t("输出文件"));
                        changed |= ui
                            .add(egui::TextEdit::singleline(&mut d.dest_input).desired_width(360.0))
                            .changed();
                    });
                    ui.horizontal(|ui| {
                        ui.label(crate::i18n::t("格式"));
                        for (label, format) in [
                            ("JPEG", ExportFormat::Jpeg),
                            ("PNG", ExportFormat::Png),
                            ("BMP", ExportFormat::Bmp),
                            ("TIFF", ExportFormat::Tiff),
                        ] {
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
                    if !d.transform.is_identity() {
                        ui.label(crate::i18n::tf(
                            "当前变换：{}",
                            &[&transform_summary(d.transform)],
                        ));
                        if d.crop.is_some() {
                            let mut apply = true;
                            ui.add_enabled(
                                false,
                                egui::Checkbox::new(
                                    &mut apply,
                                    crate::i18n::t("应用当前旋转/翻转"),
                                ),
                            );
                        } else {
                            changed |= ui
                                .checkbox(
                                    &mut d.apply_transform,
                                    crate::i18n::t("应用当前旋转/翻转"),
                                )
                                .changed();
                        }
                    }
                    changed |= ui
                        .checkbox(&mut d.resize_enabled, crate::i18n::t("调整尺寸"))
                        .changed();
                    if d.resize_enabled {
                        ui.horizontal(|ui| {
                            ui.label(crate::i18n::t("宽度"));
                            changed |= ui
                                .add(
                                    egui::TextEdit::singleline(&mut d.resize_width)
                                        .desired_width(70.0),
                                )
                                .changed();
                            ui.label(crate::i18n::t("高度"));
                            changed |= ui
                                .add(
                                    egui::TextEdit::singleline(&mut d.resize_height)
                                        .desired_width(70.0),
                                )
                                .changed();
                        });
                        changed |= ui
                            .checkbox(&mut d.keep_aspect, crate::i18n::t("保持比例"))
                            .changed();
                        ui.horizontal(|ui| {
                            ui.label(crate::i18n::t("重采样滤镜"));
                            egui::ComboBox::from_id_salt("export_resize_filter")
                                .selected_text(filter_label(d.filter))
                                .show_ui(ui, |ui| {
                                    for filter in [
                                        ResizeFilter::Nearest,
                                        ResizeFilter::Triangle,
                                        ResizeFilter::CatmullRom,
                                        ResizeFilter::Lanczos3,
                                    ] {
                                        if ui
                                            .selectable_value(
                                                &mut d.filter,
                                                filter,
                                                filter_label(filter),
                                            )
                                            .changed()
                                        {
                                            changed = true;
                                        }
                                    }
                                });
                        });
                    }
                    if let Some(crop) = d.crop {
                        ui.horizontal(|ui| {
                            ui.label(crate::i18n::tf(
                                "裁剪区域：{} × {} px（{}, {}）",
                                &[
                                    &crop.w.to_string(),
                                    &crop.h.to_string(),
                                    &crop.x.to_string(),
                                    &crop.y.to_string(),
                                ],
                            ));
                            if ui.button(crate::i18n::t("清除裁剪")).clicked() {
                                d.set_crop(None);
                                changed = true;
                            }
                        });
                    }
                });
                if changed {
                    d.error = None;
                    d.confirm_overwrite = false;
                }
                let live = d.preview_output_dims();
                if let Err(err) = &live {
                    ui.label(RichText::new(err).color(pal().danger));
                } else {
                    if d.resize_enabled
                        && let Ok(Some((w, h))) = &live
                    {
                        ui.label(crate::i18n::tf(
                            "将调整为 {} × {}",
                            &[&w.to_string(), &h.to_string()],
                        ));
                    }
                    if let Some(err) = &d.error {
                        ui.label(RichText::new(err).color(pal().danger));
                    }
                }
                if running {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(crate::i18n::t("正在导出…"));
                    });
                }
                ui.horizontal(|ui| {
                    let save_label = if d.confirm_overwrite {
                        crate::i18n::t("覆盖并保存")
                    } else {
                        crate::i18n::t("保存")
                    };
                    if ui
                        .add_enabled(!running && live.is_ok(), egui::Button::new(save_label))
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
            self.export_dialog = None;
        }
        if let Some(job) = submit {
            self.submit_export_job(job, ctx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::{CropRect, ExportFormat, ResizeSpec, TransformSpec};

    #[test]
    fn export_dialog_build_job_validates_and_applies_transform_and_resize() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("a.png");
        std::fs::write(&src, b"x").unwrap();
        let mut d = ExportDialog::new_save_as(
            src.clone(),
            TransformSpec {
                rotation: 1,
                flip_h: true,
                flip_v: false,
            },
            ExportFormat::Png,
            Some((400, 200)),
        );
        let job = d.build_job().unwrap();
        assert_eq!(job.dest, dir.path().join("a_edited.png"));
        assert_eq!(
            job.spec.transform,
            TransformSpec {
                rotation: 1,
                flip_h: true,
                flip_v: false
            }
        );
        assert_eq!(job.spec.crop, None);
        d.change_format(ExportFormat::Jpeg);
        assert!(d.dest_input.ends_with(".jpg"));
        d.resize_enabled = true;
        d.resize_width = "0".into();
        d.resize_height = "0".into();
        assert!(d.build_job().is_err());
        d.resize_width = "200".into();
        d.resize_height = "100".into();
        let job = d.build_job().unwrap();
        assert!(matches!(
            job.spec.resize,
            Some(ResizeSpec {
                width: 200,
                height: 100,
                keep_aspect: true,
                ..
            })
        ));
        d.apply_transform = false;
        assert!(d.build_job().unwrap().spec.transform.is_identity());
    }

    #[test]
    fn set_crop_refreshes_resize_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("a.png");
        std::fs::write(&src, b"x").unwrap();
        let mut d = ExportDialog::new_save_as(
            src,
            TransformSpec::default(),
            ExportFormat::Png,
            Some((4000, 2000)),
        );
        d.set_crop(Some(CropRect {
            x: 10,
            y: 20,
            w: 1000,
            h: 500,
        }));
        assert_eq!(d.resize_width, "1000");
        assert_eq!(d.resize_height, "500");
        d.set_crop(None);
        assert_eq!(d.resize_width, "4000");
        assert_eq!(d.resize_height, "2000");
    }

    #[test]
    fn preview_output_dims_validates_and_reports_target() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("a.png");
        std::fs::write(&src, b"x").unwrap();
        let mut d = ExportDialog::new_resize(
            src,
            TransformSpec::default(),
            ExportFormat::Png,
            Some((4000, 2000)),
        );
        d.resize_width = "1000".into();
        d.resize_height = "500".into();
        assert_eq!(d.preview_output_dims().unwrap(), Some((1000, 500)));
        d.resize_width = "0".into();
        d.resize_height = "0".into();
        assert!(d.preview_output_dims().is_err());
    }

    #[test]
    fn export_save_action_requires_second_click_for_existing_target() {
        assert!(matches!(
            export_save_action(false, false),
            ExportSaveAction::Save
        ));
        assert!(matches!(
            export_save_action(true, false),
            ExportSaveAction::NeedConfirm
        ));
        assert!(matches!(
            export_save_action(true, true),
            ExportSaveAction::Save
        ));
    }

    #[test]
    fn transform_summary_formats_rotation_and_flips() {
        assert_eq!(
            transform_summary(TransformSpec {
                rotation: 1,
                flip_h: true,
                flip_v: false
            }),
            "旋转 90° · 水平翻转"
        );
        assert_eq!(
            transform_summary(TransformSpec {
                rotation: 0,
                flip_h: false,
                flip_v: true
            }),
            "垂直翻转"
        );
        assert_eq!(transform_summary(TransformSpec::default()), "无");
    }

    #[test]
    fn crop_forces_captured_transform() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("a.png");
        std::fs::write(&src, b"x").unwrap();
        let transform = TransformSpec {
            rotation: 1,
            flip_h: false,
            flip_v: false,
        };
        let mut d = ExportDialog::new_save_as(src, transform, ExportFormat::Png, Some((400, 200)));
        d.crop = Some(CropRect {
            x: 0,
            y: 0,
            w: 100,
            h: 50,
        });
        d.apply_transform = false;
        let job = d.build_job().unwrap();
        assert_eq!(job.spec.transform, transform);
        assert_eq!(job.spec.crop, d.crop);
    }

    #[test]
    fn export_open_guard_rejects_running_job() {
        assert!(export_open_allowed(false));
        assert!(!export_open_allowed(true));
    }

    #[test]
    fn reference_dims_reflects_rotation_and_crop() {
        assert_eq!(
            reference_dims(Some((400, 200)), TransformSpec::default(), None),
            Some((400, 200))
        );
        assert_eq!(
            reference_dims(
                Some((400, 200)),
                TransformSpec {
                    rotation: 1,
                    ..Default::default()
                },
                None
            ),
            Some((200, 400))
        );
        assert_eq!(
            reference_dims(
                Some((400, 200)),
                TransformSpec::default(),
                Some(CropRect {
                    x: 0,
                    y: 0,
                    w: 100,
                    h: 50
                })
            ),
            Some((100, 50))
        );
        assert_eq!(reference_dims(None, TransformSpec::default(), None), None);
    }
}
