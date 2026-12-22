//! Dedicated settings page (rendered in the main window instead of a popup).

use std::time::Instant;

use crate::ImageBrowser;
use crate::config;
use crate::model::{GridSize, SortType, ThemePref, UiFontPref, WheelMode};
use crate::platform;
use crate::remote::{self, RemoteConnection, RemoteKind};
use crate::sftp::SftpConnection;
use crate::smb::SmbConnection;
use crate::thumbnail;
use crate::ui::tokens::pal;
use crate::webdav::WebDavConnection;
use eframe::egui;
use egui::RichText;

pub(crate) struct RemoteForm {
    pub(crate) kind: RemoteKind,
    pub(crate) smb_host: String,
    pub(crate) smb_share: String,
    pub(crate) smb_path: String,
    pub(crate) smb_domain: String,
    pub(crate) smb_username: String,
    pub(crate) smb_password: String,
    pub(crate) smb_guest: bool,
    pub(crate) webdav_url: String,
    pub(crate) webdav_path: String,
    pub(crate) webdav_username: String,
    pub(crate) webdav_password: String,
    pub(crate) webdav_insecure_tls: bool,
    pub(crate) sftp_host: String,
    pub(crate) sftp_port: String,
    pub(crate) sftp_path: String,
    pub(crate) sftp_username: String,
    pub(crate) sftp_key_path: String,
    pub(crate) sftp_password: String,
    pub(crate) save: bool,
    pub(crate) show_password: bool,
    pub(crate) error: Option<String>,
    pub(crate) busy: bool,
}

impl Default for RemoteForm {
    fn default() -> Self {
        Self {
            kind: RemoteKind::Smb,
            smb_host: String::new(),
            smb_share: String::new(),
            smb_path: String::new(),
            smb_domain: String::new(),
            smb_username: String::new(),
            smb_password: String::new(),
            smb_guest: true,
            webdav_url: String::new(),
            webdav_path: String::new(),
            webdav_username: String::new(),
            webdav_password: String::new(),
            webdav_insecure_tls: false,
            sftp_host: String::new(),
            sftp_port: "22".into(),
            sftp_path: String::new(),
            sftp_username: String::new(),
            sftp_key_path: String::new(),
            sftp_password: String::new(),
            save: true,
            show_password: false,
            error: None,
            busy: false,
        }
    }
}

impl RemoteForm {
    pub(crate) fn build_connection(&self) -> Result<RemoteConnection, String> {
        match self.kind {
            RemoteKind::Smb => {
                let conn = SmbConnection {
                    host: self.smb_host.clone(),
                    share: self.smb_share.clone(),
                    path: self.smb_path.clone(),
                    domain: self.smb_domain.clone(),
                    username: self.smb_username.clone(),
                    password: self.smb_password.clone(),
                    password_saved: false,
                    guest: self.smb_guest,
                }
                .normalized();
                conn.validate()?;
                Ok(RemoteConnection::Smb(conn))
            }
            RemoteKind::WebDav => {
                let conn = WebDavConnection {
                    url: self.webdav_url.clone(),
                    path: self.webdav_path.clone(),
                    username: self.webdav_username.clone(),
                    password: self.webdav_password.clone(),
                    password_saved: false,
                    insecure_tls: self.webdav_insecure_tls,
                }
                .normalized();
                conn.validate()?;
                Ok(RemoteConnection::WebDav(conn))
            }
            RemoteKind::Sftp => {
                let port = if self.sftp_port.trim().is_empty() {
                    22
                } else {
                    self.sftp_port
                        .trim()
                        .parse::<u16>()
                        .map_err(|_| crate::i18n::t("端口格式不正确").to_string())?
                };
                let conn = SftpConnection {
                    host: self.sftp_host.clone(),
                    port,
                    path: self.sftp_path.clone(),
                    username: self.sftp_username.clone(),
                    key_path: self.sftp_key_path.clone(),
                    password: self.sftp_password.clone(),
                    password_saved: false,
                }
                .normalized();
                conn.validate()?;
                Ok(RemoteConnection::Sftp(conn))
            }
        }
    }

    pub(crate) fn form_key(&self) -> Option<String> {
        self.build_connection().ok().map(|c| c.key())
    }

    pub(crate) fn clear_inputs(&mut self) {
        self.smb_host.clear();
        self.smb_share.clear();
        self.smb_path.clear();
        self.smb_domain.clear();
        self.smb_username.clear();
        self.smb_password.clear();
        self.webdav_url.clear();
        self.webdav_path.clear();
        self.webdav_username.clear();
        self.webdav_password.clear();
        self.webdav_insecure_tls = false;
        self.sftp_host.clear();
        self.sftp_port = "22".into();
        self.sftp_path.clear();
        self.sftp_username.clear();
        self.sftp_key_path.clear();
        self.sftp_password.clear();
    }
}

fn connection_user_label(conn: &RemoteConnection) -> String {
    match conn {
        RemoteConnection::Smb(c) => {
            if c.guest {
                crate::i18n::t("访客").to_string()
            } else if c.domain.is_empty() {
                c.username.clone()
            } else {
                format!("{}\\{}", c.domain, c.username)
            }
        }
        RemoteConnection::WebDav(c) => {
            if c.username.is_empty() {
                crate::i18n::t("匿名").to_string()
            } else {
                c.username.clone()
            }
        }
        RemoteConnection::Sftp(c) => c.username.clone(),
    }
}

fn section(ui: &mut egui::Ui, id: &str, title: impl Into<String>, add: impl FnOnce(&mut egui::Ui)) {
    let title = title.into();
    egui::Frame::default()
        .fill(pal().surface)
        .stroke(egui::Stroke::new(1.0, pal().border))
        .corner_radius(12)
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new(title)
                    .size(crate::ui::tokens::font_px(14.0))
                    .strong()
                    .color(pal().text),
            );
            ui.add_space(8.0);
            egui::Grid::new(id)
                .num_columns(2)
                .spacing([20.0, 10.0])
                .show(ui, add);
        });
    ui.add_space(12.0);
}

fn section_plain(ui: &mut egui::Ui, title: impl Into<String>, add: impl FnOnce(&mut egui::Ui)) {
    let title = title.into();
    egui::Frame::default()
        .fill(pal().surface)
        .stroke(egui::Stroke::new(1.0, pal().border))
        .corner_radius(12)
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new(title)
                    .size(crate::ui::tokens::font_px(14.0))
                    .strong()
                    .color(pal().text),
            );
            ui.add_space(8.0);
            add(ui);
        });
    ui.add_space(12.0);
}

fn field_label(ui: &mut egui::Ui, text: impl Into<String>) {
    let text = text.into();
    ui.allocate_ui_with_layout(
        egui::vec2(76.0, 22.0),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.label(
                RichText::new(text)
                    .size(crate::ui::tokens::font_px(13.0))
                    .color(pal().text),
            );
        },
    );
}

fn label(ui: &mut egui::Ui, text: impl Into<String>) {
    ui.label(
        RichText::new(text)
            .size(crate::ui::tokens::font_px(13.0))
            .color(pal().text),
    );
}

fn hint(ui: &mut egui::Ui, text: impl Into<String>) {
    ui.label(
        RichText::new(text)
            .size(crate::ui::tokens::font_px(11.5))
            .color(pal().text_muted),
    );
}

fn editors_settings_section(
    ui: &mut egui::Ui,
    editors: &mut Vec<crate::config::ExternalEditor>,
    dirty: &mut bool,
    editor_name: &mut String,
    editor_command: &mut String,
    editor_args: &mut String,
) {
    section_plain(ui, crate::i18n::t("外部编辑器"), |ui| {
        if editors.is_empty() {
            hint(ui, crate::i18n::t("尚未配置外部编辑器"));
        } else {
            let mut remove: Option<usize> = None;
            for (i, editor) in editors.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(format!("{}  ·  {}", editor.name, editor.command));
                    if ui.button(crate::i18n::t("删除")).clicked() {
                        remove = Some(i);
                    }
                });
            }
            if let Some(i) = remove {
                editors.remove(i);
                *dirty = true;
            }
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut *editor_name)
                    .hint_text(crate::i18n::t("名称"))
                    .desired_width(120.0),
            );
            ui.add(
                egui::TextEdit::singleline(&mut *editor_command)
                    .hint_text(crate::i18n::t("命令"))
                    .desired_width(180.0),
            );
        });
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut *editor_args)
                    .hint_text(crate::i18n::t("参数模板"))
                    .desired_width(320.0),
            );
            let can_add = !editor_name.trim().is_empty() && !editor_command.trim().is_empty();
            if ui
                .add_enabled(can_add, egui::Button::new(crate::i18n::t("添加")))
                .clicked()
            {
                editors.push(crate::config::ExternalEditor {
                    name: editor_name.trim().to_string(),
                    command: editor_command.trim().to_string(),
                    args_template: editor_args.trim().to_string(),
                });
                editor_name.clear();
                editor_command.clear();
                editor_args.clear();
                *dirty = true;
            }
        });
        hint(
            ui,
            crate::i18n::t("参数模板（可选，占位符：{path} {name} {dir}）"),
        );
        hint(ui, crate::i18n::t("参数留空时自动把文件路径作为参数"));
    });
}

fn font_pref_label(pref: &UiFontPref) -> String {
    match pref {
        UiFontPref::Bundled => crate::i18n::t("内置字体（Sarasa 子集）"),
        UiFontPref::System => crate::i18n::t("系统默认字体"),
        UiFontPref::Custom(name) => name.clone(),
    }
}

#[derive(Default)]
struct SettingsActions {
    unsupported_changed: bool,
    clear_cache: bool,
    open_config_dir: bool,
    open_lang_dir: bool,
    open_font_dir: bool,
    help_clicked: bool,
    about_clicked: bool,
    connect_request: Option<(RemoteConnection, bool)>,
    disconnect_request: Option<RemoteConnection>,
    delete_saved: Option<RemoteConnection>,
}

impl ImageBrowser {
    pub(crate) fn draw_settings_page(&mut self, ui: &mut egui::Ui) {
        let mut actions = SettingsActions::default();
        let ctx = ui.ctx().clone();

        let mut scroll = egui::ScrollArea::vertical()
            .id_salt("settings_scroll")
            .auto_shrink([false, false]);
        if self.smoke.as_ref().is_some_and(|s| s.settings_smb) {
            scroll = scroll.vertical_scroll_offset(700.0);
        }
        scroll.show(ui, |ui| {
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
                    ui.label(
                        RichText::new(crate::i18n::t("设置"))
                            .size(crate::ui::tokens::font_px(22.0))
                            .strong()
                            .color(pal().text),
                    );
                    ui.label(
                        RichText::new(crate::i18n::t("更改会自动保存到本机配置文件"))
                            .size(crate::ui::tokens::font_px(12.0))
                            .color(pal().text_2),
                    );
                    ui.add_space(14.0);
                    ui.add_space(14.0);

                    self.settings_appearance_section(ui, &mut actions);
                    self.settings_browsing_section(ui, &mut actions);
                    self.settings_viewer_section(ui, &mut actions);
                    self.settings_editors_section(ui);
                    self.settings_remote_section(ui, &mut actions);
                    self.settings_storage_section(ui, &mut actions);

                    ui.horizontal(|ui| {
                        if ui.button(crate::i18n::t("帮助与快捷键")).clicked() {
                            actions.help_clicked = true;
                        }
                        if ui.button(crate::i18n::t("关于微图 PikoViewer")).clicked() {
                            actions.about_clicked = true;
                        }
                    });
                    ui.add_space(20.0);
                });
            });
        });

        self.apply_settings_actions(actions, &ctx);
    }

    fn settings_appearance_section(&mut self, ui: &mut egui::Ui, actions: &mut SettingsActions) {
        section(
            ui,
            "settings_appearance",
            crate::i18n::t("外观与浏览"),
            |ui| {
                label(ui, crate::i18n::t("界面语言"));
                ui.vertical(|ui| {
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .selectable_label(
                                self.settings.locale.is_empty(),
                                crate::i18n::t("跟随系统语言"),
                            )
                            .clicked()
                        {
                            self.settings.locale.clear();
                            self.settings_dirty = true;
                            crate::i18n::set_locale("");
                            self.meta_cache = None;
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Title(
                                crate::i18n::t("微图 PikoViewer"),
                            ));
                            ui.ctx().request_repaint();
                        }
                        for (code, name) in crate::i18n::available_locales() {
                            let selected = self.settings.locale == code;
                            if ui.selectable_label(selected, name).clicked() {
                                self.settings.locale = code.clone();
                                self.settings_dirty = true;
                                crate::i18n::set_locale(&code);
                                self.meta_cache = None;
                                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Title(
                                    crate::i18n::t("微图 PikoViewer"),
                                ));
                                ui.ctx().request_repaint();
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        hint(
                            ui,
                            crate::i18n::t("可将自定义语言包 JSON 放入该目录，重启后生效"),
                        );
                        if ui.button(crate::i18n::t("打开语言目录")).clicked() {
                            actions.open_lang_dir = true;
                        }
                    });
                });
                ui.end_row();

                label(ui, crate::i18n::t("主题"));
                ui.horizontal(|ui| {
                    for (text, t) in [
                        (crate::i18n::t("浅色"), ThemePref::Light),
                        (crate::i18n::t("深色"), ThemePref::Dark),
                        (crate::i18n::t("跟随系统"), ThemePref::System),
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

                label(ui, crate::i18n::t("界面字体"));
                ui.vertical(|ui| {
                    if crate::ui::fonts::should_retry_custom_font(self.font_warning.as_ref()) {
                        self.font_warning =
                            crate::ui::fonts::install_fonts(ui.ctx(), &self.settings.ui_font);
                        ui.ctx().request_repaint();
                    }
                    let custom_fonts = crate::ui::fonts::list_custom_fonts();
                    let mut next = self.settings.ui_font.clone();
                    egui::ComboBox::from_id_salt("settings_ui_font")
                        .width(260.0)
                        .selected_text(font_pref_label(&next))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut next,
                                UiFontPref::Bundled,
                                crate::i18n::t("内置字体（Sarasa 子集）"),
                            );
                            ui.selectable_value(
                                &mut next,
                                UiFontPref::System,
                                crate::i18n::t("系统默认字体"),
                            );
                            for file in &custom_fonts {
                                ui.selectable_value(
                                    &mut next,
                                    UiFontPref::Custom(file.clone()),
                                    file.as_str(),
                                );
                            }
                            if let UiFontPref::Custom(current) = &self.settings.ui_font
                                && !custom_fonts.iter().any(|file| file == current)
                            {
                                ui.selectable_value(
                                    &mut next,
                                    self.settings.ui_font.clone(),
                                    crate::i18n::tf("{}（不可用）", &[current]),
                                );
                            }
                        });
                    if next != self.settings.ui_font {
                        self.settings.ui_font = crate::ui::fonts::normalize_ui_font_pref(next);
                        self.settings_dirty = true;
                        self.font_warning =
                            crate::ui::fonts::install_fonts(ui.ctx(), &self.settings.ui_font);
                        ui.ctx().request_repaint();
                    }
                    ui.horizontal(|ui| {
                        hint(
                            ui,
                            crate::i18n::t("将 .ttf / .otf 字体文件放入该目录后在此选择"),
                        );
                        if ui.button(crate::i18n::t("打开字体目录")).clicked() {
                            actions.open_font_dir = true;
                        }
                    });
                    if let Some(warning) = &self.font_warning {
                        let msg = match warning {
                            crate::ui::fonts::FontWarning::SystemMissing => {
                                crate::i18n::t("未找到系统字体，已使用内置字体")
                            }
                            crate::ui::fonts::FontWarning::CustomLoadFailed { name, .. } => {
                                crate::i18n::tf("无法加载字体 {}，已使用内置字体", &[name])
                            }
                        };
                        ui.label(
                            RichText::new(msg)
                                .size(crate::ui::tokens::font_px(12.0))
                                .color(pal().danger),
                        );
                    }
                    if matches!(
                        self.font_warning,
                        Some(crate::ui::fonts::FontWarning::CustomLoadFailed { .. })
                    ) {
                        ui.ctx()
                            .request_repaint_after(std::time::Duration::from_secs(1));
                    }
                });
                ui.end_row();

                label(ui, crate::i18n::t("界面字号"));
                let mut scale = self.settings.font_scale;
                let resp = ui.add(
                    egui::Slider::new(
                        &mut scale,
                        crate::ui::tokens::MIN_FONT_SCALE..=crate::ui::tokens::MAX_FONT_SCALE,
                    )
                    .step_by(0.05)
                    .custom_formatter(|x, _| format!("{:.0}%", x * 100.0))
                    .custom_parser(|s| {
                        crate::ui::tokens::parse_font_scale_percent(s).map(f64::from)
                    }),
                );
                if resp.changed() {
                    self.settings.font_scale = crate::ui::tokens::set_font_scale(scale);
                    self.settings_dirty = true;
                    crate::ui::theme::install_theme(ui.ctx());
                    ui.ctx().request_repaint();
                }
                ui.end_row();

                label(ui, crate::i18n::t("缩略图网格尺寸"));
                ui.horizontal(|ui| {
                    for (text, gs) in [
                        (crate::i18n::t("小"), GridSize::Small),
                        (crate::i18n::t("中"), GridSize::Middle),
                        (crate::i18n::t("大"), GridSize::Large),
                    ] {
                        if ui.selectable_label(self.grid_size == gs, text).clicked() {
                            self.grid_size = gs;
                            self.settings.grid_size = gs;
                            self.settings_dirty = true;
                        }
                    }
                });
                ui.end_row();

                label(ui, crate::i18n::t("预览面板"));
                if ui
                    .checkbox(
                        &mut self.settings.preview_bar,
                        crate::i18n::t("在目录树下方显示预览与信息"),
                    )
                    .changed()
                {
                    self.settings_dirty = true;
                }
                ui.end_row();

                label(ui, crate::i18n::t("不支持的文件"));
                let resp = ui.checkbox(
                    &mut self.settings.show_unsupported,
                    crate::i18n::t("在网格中显示不支持的文件"),
                );
                if resp.changed() {
                    self.settings_dirty = true;
                    actions.unsupported_changed = true;
                }
                ui.end_row();
            },
        );
    }

    fn settings_browsing_section(&mut self, ui: &mut egui::Ui, _actions: &mut SettingsActions) {
        section(
            ui,
            "settings_browsing",
            crate::i18n::t("排序与搜索"),
            |ui| {
                label(ui, crate::i18n::t("默认排序"));
                ui.horizontal(|ui| {
                    for (text, t) in [
                        (crate::i18n::t("名称"), SortType::FileName),
                        (crate::i18n::t("大小"), SortType::FileLength),
                        (crate::i18n::t("类型"), SortType::FileType),
                        (crate::i18n::t("创建时间"), SortType::CreateTime),
                        (crate::i18n::t("修改时间"), SortType::LastModified),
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

                label(ui, crate::i18n::t("排序方向"));
                if ui
                    .checkbox(&mut self.settings.sort_desc, crate::i18n::t("降序排列"))
                    .changed()
                {
                    self.settings_dirty = true;
                    self.sort_files();
                }
                ui.end_row();

                label(ui, crate::i18n::t("递归搜索"));
                if ui
                    .checkbox(
                        &mut self.settings.recursive_search,
                        crate::i18n::t("搜索文件名时包含子文件夹"),
                    )
                    .changed()
                {
                    self.settings_dirty = true;
                    ui.ctx().request_repaint();
                }
                ui.end_row();

                label(ui, crate::i18n::t("启动行为"));
                ui.vertical(|ui| {
                    if ui
                        .checkbox(
                            &mut self.settings.remember_last_dir,
                            crate::i18n::t("启动时恢复上次打开的文件夹"),
                        )
                        .changed()
                    {
                        self.settings_dirty = true;
                    }
                    hint(ui, crate::i18n::t("取消勾选后每次启动回到默认图片目录"));
                });
                ui.end_row();

                label(ui, crate::i18n::t("文件操作"));
                if ui
                    .checkbox(
                        &mut self.settings.confirm_delete,
                        crate::i18n::t("删除前弹出确认"),
                    )
                    .changed()
                {
                    self.settings_dirty = true;
                }
                ui.end_row();
            },
        );
    }

    fn settings_viewer_section(&mut self, ui: &mut egui::Ui, _actions: &mut SettingsActions) {
        section(
            ui,
            "settings_viewer",
            crate::i18n::t("查看器与视频"),
            |ui| {
                label(ui, crate::i18n::t("胶片条"));
                if ui
                    .checkbox(
                        &mut self.settings.filmstrip,
                        crate::i18n::t("在查看器顶部显示缩略图胶片条"),
                    )
                    .changed()
                {
                    self.settings_dirty = true;
                }
                ui.end_row();

                label(ui, crate::i18n::t("全屏信息叠加"));
                if ui
                    .checkbox(
                        &mut self.settings.fullscreen_info_overlay,
                        crate::i18n::t("全屏时显示文件信息叠加"),
                    )
                    .changed()
                {
                    self.settings_dirty = true;
                }
                ui.end_row();

                label(ui, crate::i18n::t("滚轮行为"));
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        for (text, mode) in [
                            (crate::i18n::t("缩放"), WheelMode::Zoom),
                            (crate::i18n::t("翻页"), WheelMode::Navigate),
                        ] {
                            if ui
                                .selectable_label(self.settings.wheel_mode == mode, text)
                                .clicked()
                            {
                                self.settings.wheel_mode = mode;
                                self.settings_dirty = true;
                            }
                        }
                    });
                    hint(ui, crate::i18n::t("翻页模式下使用 Ctrl+滚轮缩放"));
                });
                ui.end_row();

                label(ui, crate::i18n::t("幻灯片间隔"));
                let mut interval_changed = false;
                ui.horizontal(|ui| {
                    ui.spacing_mut().slider_width = 240.0;
                    ui.visuals_mut().widgets.inactive.bg_fill = pal().border_strong;
                    interval_changed = ui
                        .add(
                            egui::Slider::new(&mut self.settings.slide_interval_ms, 500..=15000)
                                .suffix(" ms"),
                        )
                        .changed();
                });
                if interval_changed {
                    self.settings_dirty = true;
                }
                ui.end_row();

                label(ui, crate::i18n::t("幻灯片顺序"));
                if ui
                    .checkbox(
                        &mut self.settings.slideshow_shuffle,
                        crate::i18n::t("幻灯片随机顺序"),
                    )
                    .changed()
                {
                    self.settings_dirty = true;
                    if !self.settings.slideshow_shuffle {
                        self.slideshow_bag.clear();
                    }
                }
                ui.end_row();

                label(ui, crate::i18n::t("视频音量"));
                let mut volume_changed = false;
                ui.horizontal(|ui| {
                    ui.spacing_mut().slider_width = 240.0;
                    ui.visuals_mut().widgets.inactive.bg_fill = pal().border_strong;
                    volume_changed = ui
                        .add(
                            egui::Slider::new(&mut self.settings.video_volume, 0.0..=1.0)
                                .custom_formatter(|x, _| format!("{:.0}%", x * 100.0)),
                        )
                        .changed();
                });
                if volume_changed {
                    self.settings_dirty = true;
                    if let Some(v) = &mut self.video {
                        v.volume = self.settings.video_volume;
                    }
                    let _ = self
                        .video_cmd_tx
                        .send(crate::media::video::VideoCmd::SetVolume(
                            self.settings.video_volume,
                        ));
                }
                ui.end_row();

                label(ui, crate::i18n::t("视频静音"));
                if ui
                    .checkbox(
                        &mut self.settings.video_muted,
                        crate::i18n::t("默认静音播放"),
                    )
                    .changed()
                {
                    self.settings_dirty = true;
                    if let Some(v) = &mut self.video {
                        v.muted = self.settings.video_muted;
                    }
                    let _ = self
                        .video_cmd_tx
                        .send(crate::media::video::VideoCmd::SetMuted(
                            self.settings.video_muted,
                        ));
                }
                ui.end_row();
            },
        );
    }

    fn settings_editors_section(&mut self, ui: &mut egui::Ui) {
        editors_settings_section(
            ui,
            &mut self.settings.external_editors,
            &mut self.settings_dirty,
            &mut self.editor_name,
            &mut self.editor_command,
            &mut self.editor_args,
        );
    }

    fn settings_remote_section(&mut self, ui: &mut egui::Ui, actions: &mut SettingsActions) {
        section_plain(
            ui,
            crate::i18n::t("网络连接（SMB / WebDAV / SFTP）"),
            |ui| {
                self.settings_remote_connections(ui, actions);
                self.settings_remote_form(ui, actions);
            },
        );
    }

    fn settings_remote_connections(&mut self, ui: &mut egui::Ui, actions: &mut SettingsActions) {
        let connected = remote::connected_paths();
        ui.horizontal(|ui| {
            field_label(ui, crate::i18n::t("已连接"));
            if connected.is_empty() {
                hint(ui, crate::i18n::t("尚未连接远程路径"));
            } else {
                ui.vertical(|ui| {
                    for conn in &connected {
                        ui.horizontal(|ui| {
                            ui.label(format!(
                                "[{}] {}",
                                conn.protocol_label(),
                                conn.display_path()
                            ));
                            ui.label(
                                RichText::new(crate::i18n::t("已连接"))
                                    .size(crate::ui::tokens::font_px(11.5))
                                    .color(pal().accent_text),
                            );
                            if ui.button(crate::i18n::t("断开")).clicked() {
                                actions.disconnect_request = Some(conn.clone());
                            }
                        });
                    }
                });
            }
        });

        let saved = remote::saved_connections(&self.settings);
        if !saved.is_empty() {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                field_label(ui, crate::i18n::t("已保存路径"));
                ui.vertical(|ui| {
                    for c in &saved {
                        let is_connected = c.is_connected();
                        ui.horizontal(|ui| {
                            let who = connection_user_label(c);
                            ui.label(format!(
                                "[{}] {}  ·  {}",
                                c.protocol_label(),
                                c.display_path(),
                                who
                            ));
                            if is_connected {
                                if ui.button(crate::i18n::t("断开")).clicked() {
                                    actions.disconnect_request = Some(c.clone());
                                }
                            } else if ui
                                .add_enabled(
                                    !self.remote_form.busy,
                                    egui::Button::new(crate::i18n::t("连接")),
                                )
                                .clicked()
                            {
                                actions.connect_request = Some((c.clone(), false));
                            }
                            if ui.button(crate::i18n::t("删除")).clicked() {
                                actions.delete_saved = Some(c.clone());
                            }
                        });
                    }
                });
            });
        }
    }

    fn settings_remote_form(&mut self, ui: &mut egui::Ui, actions: &mut SettingsActions) {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            field_label(ui, crate::i18n::t("添加连接"));
            ui.label(
                RichText::new(crate::i18n::t("填写协议、地址与可选路径后添加连接"))
                    .size(crate::ui::tokens::font_px(11.5))
                    .color(pal().text_muted),
            );
        });
        ui.horizontal(|ui| {
            field_label(ui, crate::i18n::t("协议"));
            for kind in RemoteKind::all() {
                ui.selectable_value(&mut self.remote_form.kind, kind, kind.label());
            }
        });
        ui.add_space(2.0);

        match self.remote_form.kind {
            RemoteKind::Smb => {
                ui.horizontal(|ui| {
                    field_label(ui, crate::i18n::t("主机"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.remote_form.smb_host)
                            .hint_text(crate::i18n::t("192.168.1.10 或 nas.local"))
                            .desired_width(300.0),
                    );
                });
                ui.horizontal(|ui| {
                    field_label(ui, crate::i18n::t("共享"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.remote_form.smb_share)
                            .hint_text("photos")
                            .desired_width(300.0),
                    );
                });
                ui.horizontal(|ui| {
                    field_label(ui, crate::i18n::t("路径（可选）"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.remote_form.smb_path)
                            .hint_text(crate::i18n::t(
                                "共享内子目录，例如 2024/旅行（留空为共享根）",
                            ))
                            .desired_width(300.0),
                    );
                });
                ui.horizontal(|ui| {
                    field_label(ui, crate::i18n::t("认证"));
                    ui.checkbox(
                        &mut self.remote_form.smb_guest,
                        crate::i18n::t("访客 / 匿名访问"),
                    );
                });
                if !self.remote_form.smb_guest {
                    ui.horizontal(|ui| {
                        field_label(ui, crate::i18n::t("域（可选）"));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.remote_form.smb_domain)
                                .hint_text("WORKGROUP")
                                .desired_width(300.0),
                        );
                    });
                    ui.horizontal(|ui| {
                        field_label(ui, crate::i18n::t("用户名"));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.remote_form.smb_username)
                                .desired_width(300.0),
                        );
                    });
                    ui.horizontal(|ui| {
                        field_label(ui, crate::i18n::t("密码"));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.remote_form.smb_password)
                                .password(!self.remote_form.show_password)
                                .desired_width(300.0),
                        );
                    });
                }
            }
            RemoteKind::WebDav => {
                ui.horizontal(|ui| {
                    field_label(ui, crate::i18n::t("服务器地址"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.remote_form.webdav_url)
                            .hint_text("https://nas.local:5006/dav")
                            .desired_width(300.0),
                    );
                });
                ui.horizontal(|ui| {
                    field_label(ui, crate::i18n::t("路径（可选）"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.remote_form.webdav_path)
                            .hint_text(crate::i18n::t("服务器地址下的子目录，留空为地址根"))
                            .desired_width(300.0),
                    );
                });
                ui.horizontal(|ui| {
                    field_label(ui, crate::i18n::t("用户名（可选）"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.remote_form.webdav_username)
                            .desired_width(300.0),
                    );
                });
                ui.horizontal(|ui| {
                    field_label(ui, crate::i18n::t("密码（可选）"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.remote_form.webdav_password)
                            .password(!self.remote_form.show_password)
                            .desired_width(300.0),
                    );
                });
                ui.horizontal(|ui| {
                    field_label(ui, crate::i18n::t("选项"));
                    ui.checkbox(
                        &mut self.remote_form.webdav_insecure_tls,
                        crate::i18n::t("忽略 HTTPS 证书校验（仅本地 NAS）"),
                    );
                });
            }
            RemoteKind::Sftp => {
                ui.horizontal(|ui| {
                    field_label(ui, crate::i18n::t("主机"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.remote_form.sftp_host)
                            .hint_text(crate::i18n::t("192.168.1.10 或 nas.local"))
                            .desired_width(220.0),
                    );
                    ui.label(crate::i18n::t("端口"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.remote_form.sftp_port)
                            .desired_width(64.0),
                    );
                });
                ui.horizontal(|ui| {
                    field_label(ui, crate::i18n::t("路径（可选）"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.remote_form.sftp_path)
                            .hint_text(crate::i18n::t(
                                "远程目录，例如 /home/user/Pictures（留空为 /）",
                            ))
                            .desired_width(300.0),
                    );
                });
                ui.horizontal(|ui| {
                    field_label(ui, crate::i18n::t("用户名"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.remote_form.sftp_username)
                            .desired_width(300.0),
                    );
                });
                ui.horizontal(|ui| {
                    field_label(ui, crate::i18n::t("私钥文件（可选）"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.remote_form.sftp_key_path)
                            .hint_text("~/.ssh/id_ed25519")
                            .desired_width(300.0),
                    );
                });
                ui.horizontal(|ui| {
                    field_label(ui, crate::i18n::t("密码 / 密钥口令"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.remote_form.sftp_password)
                            .password(!self.remote_form.show_password)
                            .desired_width(300.0),
                    );
                });
            }
        }
        ui.horizontal(|ui| {
            field_label(ui, crate::i18n::t("选项"));
            ui.checkbox(
                &mut self.remote_form.save,
                crate::i18n::t("保存连接（密码保存到系统凭据库）"),
            );
            if !matches!(self.remote_form.kind, RemoteKind::Smb) || !self.remote_form.smb_guest {
                ui.checkbox(
                    &mut self.remote_form.show_password,
                    crate::i18n::t("显示密码"),
                );
            }
        });

        if let Some(err) = &self.remote_form.error {
            ui.label(
                RichText::new(err)
                    .size(crate::ui::tokens::font_px(12.0))
                    .color(pal().danger),
            );
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            field_label(ui, "");
            let text = if self.remote_form.busy {
                crate::i18n::t("连接中…")
            } else {
                crate::i18n::t("连接")
            };
            if ui
                .add_enabled(!self.remote_form.busy, egui::Button::new(text))
                .clicked()
            {
                match self.remote_form.build_connection() {
                    Ok(conn) => {
                        self.remote_form.busy = true;
                        self.remote_form.error = None;
                        actions.connect_request = Some((conn, self.remote_form.save));
                    }
                    Err(e) => self.remote_form.error = Some(e),
                }
            }
            hint(ui, crate::i18n::t("保存后作为独立根节点显示在左侧目录树"));
        });
    }

    fn settings_storage_section(&mut self, ui: &mut egui::Ui, actions: &mut SettingsActions) {
        section(
            ui,
            "settings_storage",
            crate::i18n::t("缓存与数据"),
            |ui| {
                label(ui, crate::i18n::t("运行模式"));
                let mode = if crate::paths::is_portable() {
                    crate::i18n::t("便携模式（数据保存在程序目录 data/）")
                } else {
                    crate::i18n::t("标准模式")
                };
                ui.label(
                    RichText::new(mode)
                        .size(crate::ui::tokens::font_px(12.0))
                        .color(pal().text_2),
                );
                ui.end_row();

                label(ui, crate::i18n::t("缩略图缓存"));
                ui.horizontal(|ui| {
                    if ui.button(crate::i18n::t("清空缩略图缓存")).clicked() {
                        actions.clear_cache = true;
                    }
                    hint(ui, crate::i18n::t("同时清理内存与磁盘缓存"));
                });
                ui.end_row();

                label(ui, crate::i18n::t("配置文件"));
                ui.horizontal(|ui| {
                    if ui.button(crate::i18n::t("打开配置目录")).clicked() {
                        actions.open_config_dir = true;
                    }
                    ui.label(
                        RichText::new(config::settings_path().display().to_string())
                            .size(crate::ui::tokens::font_px(11.5))
                            .color(pal().text_muted),
                    );
                });
                ui.end_row();

                label(ui, crate::i18n::t("缓存位置"));
                ui.label(
                    RichText::new(thumbnail::db_path().display().to_string())
                        .size(crate::ui::tokens::font_px(11.5))
                        .color(pal().text_muted),
                );
                ui.end_row();
            },
        );
    }

    fn apply_settings_actions(&mut self, actions: SettingsActions, ctx: &egui::Context) {
        if actions.unsupported_changed {
            self.refresh_dir();
        }
        if actions.clear_cache {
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
            remote::clear_caches();
            self.refresh_dir();
            self.toast = Some((crate::i18n::t("已清空缩略图缓存"), Instant::now()));
        }
        if actions.open_config_dir {
            let _ = self.save_settings_with_feedback();
            if let Some(parent) = config::settings_path().parent()
                && let Err(e) = platform::open_with_default(parent)
            {
                self.toast = Some((crate::i18n::tf("打开失败：{}", &[&e]), Instant::now()));
            }
        }
        if actions.open_lang_dir {
            let _ = self.save_settings_with_feedback();
            let dir = crate::paths::app_data_dir(crate::paths::AppDirKind::Config).join("lang");
            let result = std::fs::create_dir_all(&dir)
                .map_err(|e| e.to_string())
                .and_then(|()| platform::open_with_default(&dir));
            if let Err(e) = result {
                self.toast = Some((crate::i18n::tf("打开失败：{}", &[&e]), Instant::now()));
            }
        }
        if actions.open_font_dir {
            let _ = self.save_settings_with_feedback();
            let dir = crate::ui::fonts::fonts_dir();
            let result = std::fs::create_dir_all(&dir)
                .map_err(|e| e.to_string())
                .and_then(|()| platform::open_with_default(&dir));
            if let Err(e) = result {
                self.toast = Some((crate::i18n::tf("打开失败：{}", &[&e]), Instant::now()));
            }
        }
        if let Some((conn, save)) = actions.connect_request {
            self.spawn_remote_connect(conn, save, ctx);
        }
        if let Some(conn) = actions.delete_saved {
            if conn.is_connected() {
                remote::disconnect(&conn);
            }
            conn.forget_saved_password();
            match &conn {
                RemoteConnection::Smb(c) => {
                    self.settings.smb_connections.retain(|x| x.key() != c.key())
                }
                RemoteConnection::WebDav(c) => self
                    .settings
                    .webdav_connections
                    .retain(|x| x.key() != c.key()),
                RemoteConnection::Sftp(c) => self
                    .settings
                    .sftp_connections
                    .retain(|x| x.key() != c.key()),
            }
            self.settings_dirty = true;
            let _ = self.save_settings_with_feedback();
            self.subdirs_clear();
            if conn.contains_path(&self.current_dir) {
                self.navigate_to_fallback();
            }
            ctx.request_repaint();
        }
        if let Some(conn) = actions.disconnect_request {
            remote::disconnect(&conn);
            self.subdirs_clear();
            if conn.contains_path(&self.current_dir) {
                self.navigate_to_fallback();
            }
            self.toast = Some((
                crate::i18n::tf(
                    "已断开 {} {}",
                    &[conn.protocol_label(), &conn.display_path()],
                ),
                Instant::now(),
            ));
            ctx.request_repaint();
        }
        if actions.help_clicked {
            self.show_help = true;
        }
        if actions.about_clicked {
            self.show_about = true;
        }
    }

    pub(crate) fn navigate_to_fallback(&mut self) {
        let pics = platform::pictures_dir();
        let fallback = if pics.is_dir() {
            pics
        } else {
            crate::fs_scan::home_dir()
        };
        self.navigate(&fallback);
    }

    pub(crate) fn spawn_remote_connect(
        &mut self,
        conn: RemoteConnection,
        save: bool,
        ctx: &egui::Context,
    ) {
        let tx = self.remote_connect_tx.clone();
        let ctx = ctx.clone();
        self.remote_form.busy = true;
        self.remote_form.error = None;
        let spawned = std::thread::Builder::new()
            .name("remote-connect".into())
            .spawn(move || {
                let result = remote::connect(&conn);
                let _ = tx.send(remote::ConnectResult { conn, save, result });
                ctx.request_repaint();
            });
        if spawned.is_err() {
            self.remote_form.busy = false;
            self.remote_form.error = Some(crate::i18n::t("无法启动远程连接线程"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remote_form_builds_each_protocol() {
        let mut form = RemoteForm {
            smb_host: "nas".into(),
            smb_share: "photos".into(),
            smb_guest: true,
            ..Default::default()
        };
        let smb = form.build_connection().unwrap();
        assert_eq!(smb.kind(), RemoteKind::Smb);
        assert_eq!(
            smb.root_path(),
            std::path::PathBuf::from("smb://nas/photos")
        );

        form.kind = RemoteKind::WebDav;
        form.webdav_url = "https://nas.local:5006/dav".into();
        form.webdav_path = "photos".into();
        form.webdav_username = "alice".into();
        form.webdav_password = "secret".into();
        let dav = form.build_connection().unwrap();
        assert_eq!(dav.kind(), RemoteKind::WebDav);
        assert_eq!(
            dav.root_path(),
            std::path::PathBuf::from("webdavs://nas.local:5006/dav/photos")
        );
        assert!(dav.key().contains("webdav|https://nas.local:5006/dav"));

        form.kind = RemoteKind::Sftp;
        form.sftp_host = "nas.local".into();
        form.sftp_port = "2222".into();
        form.sftp_path = "home/alice".into();
        form.sftp_username = "alice".into();
        form.sftp_password = "secret".into();
        let sftp = form.build_connection().unwrap();
        assert_eq!(sftp.kind(), RemoteKind::Sftp);
        assert_eq!(
            sftp.root_path(),
            std::path::PathBuf::from("sftp://alice@nas.local:2222/home/alice")
        );

        form.sftp_port = "bad".into();
        assert!(form.build_connection().is_err());
    }

    #[test]
    fn editors_section_renders_without_grid_panic() {
        let ctx = egui::Context::default();
        let mut editors = vec![crate::config::ExternalEditor {
            name: "GIMP".into(),
            command: "gimp".into(),
            args_template: "{path}".into(),
        }];
        let mut dirty = false;
        let mut name = String::new();
        let mut command = String::new();
        let mut args = String::new();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 600.0),
            )),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            editors_settings_section(
                ui,
                &mut editors,
                &mut dirty,
                &mut name,
                &mut command,
                &mut args,
            );
        });
        out.textures_delta.clear();
        assert!(!dirty);
        assert_eq!(editors.len(), 1);
    }
}
