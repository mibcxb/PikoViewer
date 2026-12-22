//! Navigation tree sidebar.

use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::fs_scan::home_dir;
use crate::platform;
use crate::ui::tokens::pal;
use crate::{ImageBrowser, elide_text};
use eframe::egui;
use egui::{Align2, Color32, FontId, Sense, Vec2};

impl ImageBrowser {
    pub(crate) fn tree_group_row(
        &self,
        ui: &mut egui::Ui,
        id: egui::Id,
        label: impl Into<String>,
        expanded: bool,
    ) -> bool {
        let _ = id;
        let label = label.into();
        let row_h = 26.0;
        let w = ui.available_width().max(120.0);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, row_h), Sense::click());
        let painter = ui.painter_at(rect);
        if resp.hovered() {
            painter.rect_filled(rect, 6.0, pal().hover);
        }
        let c = egui::pos2(rect.left() + 16.0, rect.center().y);
        let stroke = egui::Stroke::new(1.5, pal().text_2);
        if expanded {
            painter.line_segment(
                [egui::pos2(c.x - 4.0, c.y - 2.0), egui::pos2(c.x, c.y + 2.0)],
                stroke,
            );
            painter.line_segment(
                [egui::pos2(c.x, c.y + 2.0), egui::pos2(c.x + 4.0, c.y - 2.0)],
                stroke,
            );
        } else {
            painter.line_segment(
                [egui::pos2(c.x - 2.0, c.y - 4.0), egui::pos2(c.x + 2.0, c.y)],
                stroke,
            );
            painter.line_segment(
                [egui::pos2(c.x + 2.0, c.y), egui::pos2(c.x - 2.0, c.y + 4.0)],
                stroke,
            );
        }
        painter.text(
            egui::pos2(rect.left() + 32.0, rect.center().y),
            Align2::LEFT_CENTER,
            &label,
            FontId::proportional(crate::ui::tokens::font_px(12.0)),
            pal().text_2,
        );
        resp.on_hover_text(&label).clicked()
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn tree_row(
        &mut self,
        ui: &mut egui::Ui,
        id: egui::Id,
        label: impl Into<String>,
        depth: usize,
        has_children: bool,
        expanded: bool,
        selected: bool,
        icon: &str,
        tint: Color32,
    ) -> (bool, bool, egui::Response) {
        let label = label.into();
        let row_h = 28.0;
        let w = ui.available_width().max(120.0);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, row_h), Sense::click());
        let painter = ui.painter_at(rect);
        if selected {
            painter.rect_filled(rect, 6.0, pal().selection_bg);
        } else if resp.hovered() {
            painter.rect_filled(rect, 6.0, pal().hover);
        }
        let indent = 8.0 + depth as f32 * 14.0;
        let chev_rect = egui::Rect::from_min_size(
            egui::pos2(rect.left() + indent, rect.top()),
            Vec2::new(18.0, row_h),
        );
        let chev_clicked = if has_children {
            let r = ui.interact(chev_rect, id.with("chev"), Sense::click());
            let c = chev_rect.center();
            let stroke = egui::Stroke::new(
                1.5,
                if selected {
                    pal().accent_text
                } else {
                    pal().text_2
                },
            );
            if expanded {
                painter.line_segment(
                    [egui::pos2(c.x - 4.0, c.y - 2.0), egui::pos2(c.x, c.y + 2.0)],
                    stroke,
                );
                painter.line_segment(
                    [egui::pos2(c.x, c.y + 2.0), egui::pos2(c.x + 4.0, c.y - 2.0)],
                    stroke,
                );
            } else {
                painter.line_segment(
                    [egui::pos2(c.x - 2.0, c.y - 4.0), egui::pos2(c.x + 2.0, c.y)],
                    stroke,
                );
                painter.line_segment(
                    [egui::pos2(c.x + 2.0, c.y), egui::pos2(c.x - 2.0, c.y + 4.0)],
                    stroke,
                );
            }
            r.clicked()
        } else {
            false
        };
        let icon_x = rect.left() + indent + 20.0;
        if let Some(t) = self.icons.texture(icon) {
            let size = 16.0;
            let r = egui::Rect::from_min_size(
                egui::pos2(icon_x, rect.center().y - size / 2.0),
                Vec2::splat(size),
            );
            painter.image(
                t.tex.id(),
                r,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                if selected { pal().accent } else { tint },
            );
        }
        let text_x = icon_x + 22.0;
        let max_w = (rect.right() - 8.0 - text_x).max(24.0);
        let shown = elide_text(&label, max_w, 13.0);
        painter.text(
            egui::pos2(text_x, rect.center().y),
            Align2::LEFT_CENTER,
            shown,
            FontId::proportional(crate::ui::tokens::font_px(13.0)),
            if selected {
                pal().accent_text
            } else {
                pal().text
            },
        );
        if selected {
            painter.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(rect.left() + 1.0, rect.center().y - 8.0),
                    Vec2::new(2.0, 16.0),
                ),
                1.0,
                pal().accent,
            );
        }
        let row_clicked = resp.clicked();
        let resp = resp.on_hover_text(&label);
        if selected && self.tree_scroll_to > 0 {
            self.tree_scroll_y = Some(rect.center().y - ui.max_rect().top());
        }
        (row_clicked && !chev_clicked, chev_clicked, resp)
    }

    pub(crate) fn tree_sidebar(&mut self, ui: &mut egui::Ui) {
        let home = home_dir();
        let mut go: Option<PathBuf> = None;
        let mut toggle: Option<(PathBuf, bool)> = None;
        let mut quick_open = self.tree_quick_open;
        let mut computer_open = self.tree_computer_open;
        let mut remote_to_connect: Option<crate::remote::RemoteConnection> = None;
        let id_base = ui.scope_id();
        let mut favorites_open = self.favorites_open;

        if !self.settings.favorites.is_empty() {
            if self.tree_group_row(
                ui,
                id_base.with("grp_favorites"),
                crate::i18n::t("收藏"),
                favorites_open,
            ) {
                favorites_open = !favorites_open;
            }
            if favorites_open {
                let current_idx =
                    crate::config::favorite_index(&self.settings.favorites, &self.current_dir);
                let favorites = self.settings.favorites.clone();
                let mut remove_favorite: Option<PathBuf> = None;
                for (idx, fav) in favorites.iter().enumerate() {
                    let label = fav
                        .file_name()
                        .and_then(|s| s.to_str())
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| crate::paths::display_path(fav));
                    let selected = current_idx == Some(idx);
                    let id = id_base.with(("favorite", idx));
                    let (clicked, _, resp) = self.tree_row(
                        ui,
                        id,
                        &label,
                        1,
                        false,
                        false,
                        selected,
                        "ic_star",
                        if selected {
                            pal().accent
                        } else {
                            pal().text_muted
                        },
                    );
                    if clicked {
                        if crate::paths::is_local_dir(fav) {
                            go = Some(fav.clone());
                        } else {
                            self.toast = Some((crate::i18n::t("文件夹不存在"), Instant::now()));
                        }
                    }
                    let fav_for_menu = fav.clone();
                    resp.context_menu(|ui| {
                        if ui.button(crate::i18n::t("取消收藏")).clicked() {
                            remove_favorite = Some(fav_for_menu.clone());
                            ui.close();
                        }
                    });
                }
                if let Some(path) = remove_favorite {
                    crate::config::toggle_favorite(&mut self.settings.favorites, &path);
                    self.settings_dirty = true;
                }
            }
        }
        self.favorites_open = favorites_open;

        if self.tree_group_row(
            ui,
            id_base.with("grp_quick"),
            crate::i18n::t("快速访问"),
            quick_open,
        ) {
            quick_open = !quick_open;
        }
        if quick_open {
            for (label, icon, path) in [
                (crate::i18n::t("图片"), "ic_image", platform::pictures_dir()),
                (
                    crate::i18n::t("桌面"),
                    "ic_desktop",
                    platform::desktop_dir(),
                ),
                (
                    crate::i18n::t("下载"),
                    "ic_download",
                    platform::downloads_dir(),
                ),
                (crate::i18n::t("主目录"), "ic_home", home.clone()),
            ] {
                if path.is_dir() {
                    let selected = self.current_dir == path;
                    let id = id_base.with(("quick", label.clone()));
                    let (clicked, _, _) = self.tree_row(
                        ui,
                        id,
                        label,
                        1,
                        false,
                        false,
                        selected,
                        icon,
                        pal().text_muted,
                    );
                    if clicked {
                        go = Some(path);
                    }
                }
            }
        }
        // Each saved or connected remote root is parallel to "此电脑".
        let roots = self.remote_sidebar_roots();
        for conn in roots {
            let root = conn.root_path();
            if conn.is_connected() {
                self.tree_node(ui, &root, 0, &mut go, &mut toggle);
            } else {
                let selected = self.current_dir == root;
                let id = id_base.with(("remote_root", conn.key()));
                let (clicked, _, _) = self.tree_row(
                    ui,
                    id,
                    conn.display_path(),
                    0,
                    false,
                    false,
                    selected,
                    "ic_server",
                    pal().text_muted,
                );
                if clicked {
                    remote_to_connect = Some(conn);
                }
            }
        }
        if self.tree_group_row(
            ui,
            id_base.with("grp_pc"),
            crate::i18n::t("此电脑"),
            computer_open,
        ) {
            computer_open = !computer_open;
        }
        if computer_open {
            let roots = self.drives.clone();
            for root in roots {
                self.tree_node(ui, &root, 1, &mut go, &mut toggle);
            }
        }
        self.tree_quick_open = quick_open;
        self.tree_computer_open = computer_open;
        if let Some((path, state)) = toggle {
            self.tree_state.insert(path, state);
        }
        if let Some(p) = go {
            self.navigate(&p);
        }
        if let Some(conn) = remote_to_connect {
            if self.remote_form.busy {
                self.toast = Some((
                    crate::i18n::t("正在连接其他远程路径，请稍候"),
                    Instant::now(),
                ));
            } else {
                self.remote_pending_navigate = Some(conn.root_path());
                self.toast = Some((
                    crate::i18n::tf(
                        "正在连接 {} {}…",
                        &[conn.protocol_label(), &conn.display_path()],
                    ),
                    Instant::now(),
                ));
                let ctx = ui.ctx().clone();
                self.spawn_remote_connect(conn, false, &ctx);
            }
        }
    }

    fn remote_sidebar_roots(&self) -> Vec<crate::remote::RemoteConnection> {
        let mut roots = crate::remote::saved_connections(&self.settings);
        for c in crate::remote::connected_paths() {
            if !roots.iter().any(|r| r.key() == c.key()) {
                roots.push(c);
            }
        }
        roots
    }

    pub(crate) fn tree_node(
        &mut self,
        ui: &mut egui::Ui,
        path: &Path,
        depth: usize,
        go: &mut Option<PathBuf>,
        toggle: &mut Option<(PathBuf, bool)>,
    ) {
        if depth > 14 {
            return;
        }
        let loaded = self.subdirs.contains_key(path);
        if !loaded {
            self.request_subdirs(path, ui.ctx());
        }
        let subs = self.subdirs.get(path).cloned().unwrap_or_default();
        let loading = !loaded && self.subdirs_loading.contains(path);
        let has_children = !loaded || !subs.is_empty();
        let is_remote = crate::remote::is_remote_path(path);
        let name = if is_remote {
            crate::remote::display_path(path)
        } else {
            path.file_name()
                .and_then(|s| s.to_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| path.to_string_lossy().to_string())
        };
        let selected = self.current_dir == path;
        let default_expanded = if is_remote {
            let cur = self.current_dir.to_string_lossy();
            let p = path.to_string_lossy();
            cur != p && cur.starts_with(&format!("{}/", p.trim_end_matches('/')))
        } else {
            self.current_dir.starts_with(path) && self.current_dir != path
        };
        let expanded = self
            .tree_state
            .get(path)
            .copied()
            .unwrap_or(default_expanded);
        let id = ui.scope_id().with(("tree_node", path));
        let icon = if is_remote {
            if crate::remote::is_session_root(path) {
                "ic_server"
            } else {
                "ic_folder_tree"
            }
        } else if path.parent().is_none() {
            "ic_drive"
        } else {
            "ic_folder_tree"
        };
        let (clicked, chev, _) = self.tree_row(
            ui,
            id,
            &name,
            depth,
            has_children,
            expanded,
            selected,
            icon,
            pal().text_muted,
        );
        if chev {
            *toggle = Some((path.to_path_buf(), !expanded));
        }
        if clicked {
            *go = Some(path.to_path_buf());
        }
        if expanded {
            if loading {
                self.tree_loading_row(ui, depth + 1);
            } else {
                for sub in subs {
                    self.tree_node(ui, &sub, depth + 1, go, toggle);
                }
            }
        }
    }

    pub(crate) fn tree_loading_row(&self, ui: &mut egui::Ui, depth: usize) {
        let row_h = 24.0;
        let w = ui.available_width().max(120.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, row_h), Sense::hover());
        let indent = 8.0 + depth as f32 * 14.0 + 20.0;
        ui.painter().text(
            egui::pos2(rect.left() + indent, rect.center().y),
            Align2::LEFT_CENTER,
            crate::i18n::t("加载中…"),
            FontId::proportional(crate::ui::tokens::font_px(12.0)),
            pal().text_muted,
        );
    }
}
