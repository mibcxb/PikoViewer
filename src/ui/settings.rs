//! Dedicated settings page (rendered in the main window instead of a popup).

use std::time::Instant;

use crate::ImageBrowser;
use crate::config;
use crate::model::{GridSize, SortType, ThemePref};
use crate::platform;
use crate::thumbnail;
use crate::ui::tokens::pal;
use eframe::egui;
use egui::RichText;

fn section(ui: &mut egui::Ui, id: &str, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::default()
        .fill(pal().surface)
        .stroke(egui::Stroke::new(1.0, pal().border))
        .corner_radius(12)
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new(title).size(14.0).strong().color(pal().text));
            ui.add_space(8.0);
            egui::Grid::new(id)
                .num_columns(2)
                .spacing([20.0, 10.0])
                .show(ui, add);
        });
    ui.add_space(12.0);
}

fn label(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(13.0).color(pal().text));
}

fn hint(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(11.5).color(pal().text_muted));
}

impl ImageBrowser {
    pub(crate) fn draw_settings_page(&mut self, ui: &mut egui::Ui) {
        let mut unsupported_changed = false;
        let mut clear_cache = false;
        let mut open_config_dir = false;
        let mut help_clicked = false;
        let mut about_clicked = false;

        egui::ScrollArea::vertical()
            .id_salt("settings_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // Give unchecked checkboxes a visible outline on the white cards.
                ui.visuals_mut().widgets.inactive.bg_stroke =
                    egui::Stroke::new(1.0, pal().border_strong);
                let avail = ui.available_width();
                let side = ((avail - 760.0) / 2.0).max(16.0);
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.add_space(side);
                    ui.vertical(|ui| {
                        ui.set_width((avail - side * 2.0).min(760.0));
                        ui.label(RichText::new("设置").size(22.0).strong().color(pal().text));
                        ui.label(
                            RichText::new("更改会自动保存到本机配置文件")
                                .size(12.0)
                                .color(pal().text_2),
                        );
                        ui.add_space(14.0);

                        section(ui, "settings_appearance", "外观与浏览", |ui| {
                            label(ui, "主题");
                            ui.horizontal(|ui| {
                                for (text, t) in [
                                    ("浅色", ThemePref::Light),
                                    ("深色", ThemePref::Dark),
                                    ("跟随系统", ThemePref::System),
                                ] {
                                    if ui
                                        .selectable_label(self.settings.theme == t, text)
                                        .clicked()
                                    {
                                        self.settings.theme = t;
                                        self.settings_dirty = true;
                                        ui.ctx().request_repaint();
                                    }
                                }
                            });
                            ui.end_row();

                            label(ui, "缩略图网格尺寸");
                            ui.horizontal(|ui| {
                                for (text, gs) in [
                                    ("小", GridSize::Small),
                                    ("中", GridSize::Middle),
                                    ("大", GridSize::Large),
                                ] {
                                    if ui.selectable_label(self.grid_size == gs, text).clicked() {
                                        self.grid_size = gs;
                                        self.settings.grid_size = gs;
                                        self.settings_dirty = true;
                                    }
                                }
                            });
                            ui.end_row();

                            label(ui, "预览面板");
                            if ui
                                .checkbox(
                                    &mut self.settings.preview_bar,
                                    "在目录树下方显示预览与信息",
                                )
                                .changed()
                            {
                                self.settings_dirty = true;
                            }
                            ui.end_row();

                            label(ui, "不支持的文件");
                            let resp = ui.checkbox(
                                &mut self.settings.show_unsupported,
                                "在网格中显示不支持的文件",
                            );
                            if resp.changed() {
                                self.settings_dirty = true;
                                unsupported_changed = true;
                            }
                            ui.end_row();
                        });

                        section(ui, "settings_browsing", "排序与搜索", |ui| {
                            label(ui, "默认排序");
                            ui.horizontal(|ui| {
                                for (text, t) in [
                                    ("名称", SortType::FileName),
                                    ("大小", SortType::FileLength),
                                    ("类型", SortType::FileType),
                                    ("创建时间", SortType::CreateTime),
                                    ("修改时间", SortType::LastModified),
                                ] {
                                    if ui.selectable_label(self.sort_type == t, text).clicked() {
                                        self.sort_type = t;
                                        self.settings.sort_type = t;
                                        self.settings_dirty = true;
                                        self.sort_files();
                                    }
                                }
                            });
                            ui.end_row();

                            label(ui, "排序方向");
                            if ui
                                .checkbox(&mut self.settings.sort_desc, "降序排列")
                                .changed()
                            {
                                self.settings_dirty = true;
                                self.sort_files();
                            }
                            ui.end_row();

                            label(ui, "递归搜索");
                            if ui
                                .checkbox(
                                    &mut self.settings.recursive_search,
                                    "搜索文件名时包含子文件夹",
                                )
                                .changed()
                            {
                                self.settings_dirty = true;
                                ui.ctx().request_repaint();
                            }
                            ui.end_row();

                            label(ui, "启动行为");
                            ui.vertical(|ui| {
                                if ui
                                    .checkbox(
                                        &mut self.settings.remember_last_dir,
                                        "启动时恢复上次打开的文件夹",
                                    )
                                    .changed()
                                {
                                    self.settings_dirty = true;
                                }
                                hint(ui, "取消勾选后每次启动回到默认图片目录");
                            });
                            ui.end_row();

                            label(ui, "文件操作");
                            if ui
                                .checkbox(&mut self.settings.confirm_delete, "删除前弹出确认")
                                .changed()
                            {
                                self.settings_dirty = true;
                            }
                            ui.end_row();
                        });

                        section(ui, "settings_viewer", "查看器与视频", |ui| {
                            label(ui, "胶片条");
                            if ui
                                .checkbox(
                                    &mut self.settings.filmstrip,
                                    "在查看器顶部显示缩略图胶片条",
                                )
                                .changed()
                            {
                                self.settings_dirty = true;
                            }
                            ui.end_row();

                            label(ui, "幻灯片间隔");
                            let mut interval_changed = false;
                            ui.horizontal(|ui| {
                                ui.spacing_mut().slider_width = 240.0;
                                ui.visuals_mut().widgets.inactive.bg_fill = pal().border_strong;
                                interval_changed = ui
                                    .add(
                                        egui::Slider::new(
                                            &mut self.settings.slide_interval_ms,
                                            500..=15000,
                                        )
                                        .suffix(" ms"),
                                    )
                                    .changed();
                            });
                            if interval_changed {
                                self.settings_dirty = true;
                            }
                            ui.end_row();

                            label(ui, "视频音量");
                            let mut volume_changed = false;
                            ui.horizontal(|ui| {
                                ui.spacing_mut().slider_width = 240.0;
                                ui.visuals_mut().widgets.inactive.bg_fill = pal().border_strong;
                                volume_changed = ui
                                    .add(
                                        egui::Slider::new(
                                            &mut self.settings.video_volume,
                                            0.0..=1.0,
                                        )
                                        .custom_formatter(|x, _| format!("{:.0}%", x * 100.0)),
                                    )
                                    .changed();
                            });
                            if volume_changed {
                                self.settings_dirty = true;
                                if let Some(v) = &mut self.video {
                                    v.volume = self.settings.video_volume;
                                }
                                let _ = self.video_cmd_tx.send(
                                    crate::media::video::VideoCmd::SetVolume(
                                        self.settings.video_volume,
                                    ),
                                );
                            }
                            ui.end_row();

                            label(ui, "视频静音");
                            if ui
                                .checkbox(&mut self.settings.video_muted, "默认静音播放")
                                .changed()
                            {
                                self.settings_dirty = true;
                                if let Some(v) = &mut self.video {
                                    v.muted = self.settings.video_muted;
                                }
                                let _ = self.video_cmd_tx.send(
                                    crate::media::video::VideoCmd::SetMuted(
                                        self.settings.video_muted,
                                    ),
                                );
                            }
                            ui.end_row();
                        });

                        section(ui, "settings_storage", "缓存与数据", |ui| {
                            label(ui, "缩略图缓存");
                            ui.horizontal(|ui| {
                                if ui.button("清空缩略图缓存").clicked() {
                                    clear_cache = true;
                                }
                                hint(ui, "同时清理内存与磁盘缓存");
                            });
                            ui.end_row();

                            label(ui, "配置文件");
                            ui.horizontal(|ui| {
                                if ui.button("打开配置目录").clicked() {
                                    open_config_dir = true;
                                }
                                ui.label(
                                    RichText::new(config::settings_path().display().to_string())
                                        .size(11.5)
                                        .color(pal().text_muted),
                                );
                            });
                            ui.end_row();

                            label(ui, "缓存位置");
                            ui.label(
                                RichText::new(thumbnail::db_path().display().to_string())
                                    .size(11.5)
                                    .color(pal().text_muted),
                            );
                            ui.end_row();
                        });

                        ui.horizontal(|ui| {
                            if ui.button("帮助与快捷键").clicked() {
                                help_clicked = true;
                            }
                            if ui.button("关于微图 PikoViewer").clicked() {
                                about_clicked = true;
                            }
                        });
                        ui.add_space(20.0);
                    });
                });
            });

        if unsupported_changed {
            self.refresh_dir();
        }
        if clear_cache {
            self.thumbs.clear();
            self.thumb_order.clear();
            self.thumb_failed.clear();
            self.thumb_pending.clear();
            self.thumb_stamp_cache.clear();
            self.previews.clear();
            self.preview_pending.clear();
            self.preview_failed.clear();
            self.meta_cache = None;
            if let Some(db) = &self._db {
                db.clear();
            }
            self.refresh_dir();
            self.toast = Some(("已清空缩略图缓存".into(), Instant::now()));
        }
        if open_config_dir {
            config::save(&self.settings);
            if let Some(parent) = config::settings_path().parent() {
                let _ = platform::open_with_default(parent);
            }
        }
        if help_clicked {
            self.show_help = true;
        }
        if about_clicked {
            self.show_about = true;
        }
    }
}
