use crate::browser_io::{BrowserBridge, BrowserEvent, FilePayload};
use crate::model::{StateView, color_rgba};
use crate::parts::{PartsSummary, summarize};
use crate::viewport::{Viewport, ViewportAction, ViewportInput};
use eframe::egui::{self, Color32, Stroke};
use serde_json::{Value, json};

const STORAGE_KEY: &str = "quadro-autosave";
const LANGUAGE_KEY: &str = "quadro-lang";
const BG: Color32 = Color32::from_rgb(17, 24, 39);
const PANEL: Color32 = Color32::from_rgb(31, 41, 55);
const MUTED: Color32 = Color32::from_rgb(156, 163, 175);
const ACCENT: Color32 = Color32::from_rgb(37, 99, 235);

const COLORS: [(&str, &str, Color32); 4] = [
    ("red", "#e53e3e", Color32::from_rgb(229, 62, 62)),
    ("green", "#38a169", Color32::from_rgb(56, 161, 105)),
    ("blue", "#3182ce", Color32::from_rgb(49, 130, 206)),
    ("yellow", "#ecc94b", Color32::from_rgb(236, 201, 75)),
];
const LENGTHS: [u8; 3] = [15, 25, 35];
const MATERIALS: [(&str, &str, &str); 7] = [
    ("solid", "Solid", "实心"),
    ("glass", "Glass", "玻璃"),
    ("net", "Net", "网"),
    ("climb", "Climb", "攀爬"),
    ("mirror", "Mirror", "镜面"),
    ("rainbow", "Rainbow", "彩虹"),
    ("trampoline", "Tramp", "蹦床"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Language {
    En,
    Zh,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AutoSaveStatus {
    Idle,
    Saving,
    Saved,
    Error,
}

impl Language {
    fn text(self, en: &'static str, zh: &'static str) -> &'static str {
        match self {
            Self::En => en,
            Self::Zh => zh,
        }
    }
}

pub struct QuadroApp {
    viewport: Viewport,
    state: Value,
    model: StateView,
    parts: PartsSummary,
    revision: u64,
    id_seed: f64,
    language: Language,
    browser: BrowserBridge,
    linked_file: Option<String>,
    autosave_status: AutoSaveStatus,
    autosave_pending: bool,
    autosave_deadline: Option<f64>,
    filesystem_supported: bool,
    preview: bool,
    touch_device: bool,
    confirm_clear: bool,
    parts_collapsed: bool,
    toast_deadline: Option<f64>,
}

impl QuadroApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        if let Some(render_state) = &cc.wgpu_render_state {
            crate::viewport::init(render_state);
        }
        configure_style(&cc.egui_ctx);
        install_cjk_font(&cc.egui_ctx);
        let preview = web_sys::window()
            .and_then(|window| window.location().search().ok())
            .is_some_and(|search| search.contains("preview=1"));
        let state = if preview {
            engine_initial_state()
        } else {
            load_cached_state().unwrap_or_else(engine_initial_state)
        };
        let model = StateView::from_json(&state).unwrap_or_default();
        let parts = summarize(&model.design);
        let language = load_language();
        let parts_collapsed = web_sys::window()
            .and_then(|window| window.inner_width().ok())
            .and_then(|width| width.as_f64())
            .is_some_and(|width| width < 768.0);
        let mut app = Self {
            viewport: Viewport::default(),
            state,
            model,
            parts,
            revision: 0,
            id_seed: 1_000_000.0,
            language,
            browser: BrowserBridge::default(),
            linked_file: None,
            autosave_status: AutoSaveStatus::Idle,
            autosave_pending: false,
            autosave_deadline: None,
            filesystem_supported: BrowserBridge::has_file_system_access(),
            preview,
            touch_device: BrowserBridge::is_touch_device(),
            confirm_clear: false,
            parts_collapsed,
            toast_deadline: None,
        };
        app.revision = 1;
        app.viewport.set_scene(
            &app.model.design,
            &app.model.selected_ids,
            &app.model.highlighted_ids,
            app.revision,
        );
        app.publish_test_state();
        app
    }

    fn dispatch(&mut self, action: Value) {
        if self.preview && !is_preview_view_action(&action) {
            self.toast("toast.previewReadOnly");
            return;
        }
        let old_design = self.state.get("design").cloned();
        match quadro_engine::reduce_design_state_json(self.state.clone(), action, self.id_seed) {
            Ok(next) => {
                self.id_seed += 1000.0;
                self.state = next;
                self.sync_model();
                let design_changed = old_design != self.state.get("design").cloned();
                if !self.preview {
                    save_cache(&self.state);
                    if design_changed && self.linked_file.is_some() {
                        self.autosave_pending = true;
                    }
                }
            }
            Err(error) => self.toast_owned(error),
        }
    }

    fn sync_model(&mut self) {
        if let Some(model) = StateView::from_json(&self.state) {
            self.model = model;
            self.parts = summarize(&self.model.design);
            self.revision = self.revision.wrapping_add(1);
            self.viewport.set_scene(
                &self.model.design,
                &self.model.selected_ids,
                &self.model.highlighted_ids,
                self.revision,
            );
            self.publish_test_state();
        }
    }

    fn publish_test_state(&self) {
        let state = json!({
            "design": &self.model.design,
            "selectedId": &self.model.selected_id,
            "selectedIds": &self.model.selected_ids,
            "highlightedIds": &self.model.highlighted_ids,
            "selectedColor": &self.model.selected_color,
            "selectedLength": self.model.selected_length,
            "diagonal": self.model.diagonal,
            "curved": self.model.curved,
            "toast": self.model.toast,
            "history": {
                "past": self.model.past.len(),
                "future": self.model.future.len(),
            },
            "language": match self.language {
                Language::En => "en",
                Language::Zh => "zh",
            },
            "preview": self.preview,
            "touchSelectionMode": self.viewport.touch_selection_mode(),
            "hoveredId": self.viewport.hovered_id(),
            "controls": crate::acceptance::snapshot(),
        });
        if let Ok(text) = serde_json::to_string(&state) {
            self.browser.publish_state(&text);
        }
        self.publish_a11y();
    }

    fn publish_a11y(&self) {
        let mut nodes = Vec::new();
        a11y_heading(&mut nodes, 1, "QUADRO 攀爬架设计器");
        a11y_link(
            &mut nodes,
            self.text("View source on GitHub", "在 GitHub 查看源码"),
            "https://github.com/vokako/quadro-3d-designer",
        );
        a11y_command(
            &mut nodes,
            self.text("中文", "EN"),
            "toggle-language",
            false,
        );
        a11y_button(
            &mut nodes,
            format!("↶ {}", self.text("Undo", "撤销")),
            json!({ "type": "UNDO" }),
            self.model.past.is_empty(),
        );
        a11y_button(
            &mut nodes,
            format!("↷ {}", self.text("Redo", "重做")),
            json!({ "type": "REDO" }),
            self.model.future.is_empty(),
        );
        for (name, _, _) in COLORS {
            a11y_button(
                &mut nodes,
                self.color_name(name),
                json!({ "type": "SET_COLOR", "color": name }),
                false,
            );
        }
        a11y_button(
            &mut nodes,
            self.text("Random", "随机颜色"),
            json!({ "type": "SET_COLOR", "color": "random" }),
            false,
        );
        for length in LENGTHS {
            a11y_button(
                &mut nodes,
                format!("{length}cm"),
                json!({ "type": "SET_LENGTH", "length": length }),
                false,
            );
        }

        if let Some(connector_id) = self.selected_connector().map(|item| item.id.clone()) {
            if self.is_endpoint_connector(&connector_id) {
                a11y_button(
                    &mut nodes,
                    if self.model.diagonal {
                        self.text("Pick a direction…", "选择方向…")
                    } else {
                        self.text("Add 45° Corner", "添加 45° 拐角")
                    },
                    json!({ "type": "TOGGLE_DIAGONAL" }),
                    false,
                );
            }
            a11y_checkbox(
                &mut nodes,
                self.text("Curved (Half-circle)", "弯管（半圆）"),
                self.model.curved,
                json!({ "type": "TOGGLE_CURVED" }),
            );
        }

        if self.model.selected_ids.len() > 1 {
            a11y_button(
                &mut nodes,
                &match self.language {
                    Language::En => format!("Delete {} items", self.model.selected_ids.len()),
                    Language::Zh => format!("删除 {} 个", self.model.selected_ids.len()),
                },
                json!({ "type": "DELETE_SELECTED" }),
                false,
            );
        }

        let selected_id = self.model.selected_id.clone();
        if let Some(tube) = self.selected_tube().cloned() {
            let id = selected_id.clone().unwrap_or_default();
            for (name, _, _) in COLORS {
                a11y_button(
                    &mut nodes,
                    self.color_name(name),
                    json!({ "type": "EDIT_TUBE_COLOR", "tubeId": id, "color": name }),
                    false,
                );
            }
            if tube.curved.unwrap_or(false) {
                a11y_button(
                    &mut nodes,
                    self.text("↺ Left 90°", "↺ 左转 90°"),
                    json!({ "type": "ROTATE_CURVE", "tubeId": id, "direction": -1 }),
                    false,
                );
                a11y_button(
                    &mut nodes,
                    self.text("↻ Right 90°", "↻ 右转 90°"),
                    json!({ "type": "ROTATE_CURVE", "tubeId": id, "direction": 1 }),
                    false,
                );
            }
            a11y_button(
                &mut nodes,
                if self.model.panel_first_tube.is_some() {
                    self.text("Select 2nd Tube", "选择第二根管子")
                } else {
                    self.text("Add Panel", "添加面板")
                },
                json!({ "type": "ADD_PANEL", "tubeId": id }),
                false,
            );
            a11y_button(
                &mut nodes,
                if self.model.slide_first_tube.is_some() {
                    self.text("Select Vertical Tube", "选择竖直管子")
                } else {
                    self.text("Add Slide", "添加滑梯")
                },
                json!({ "type": "ADD_SLIDE", "tubeId": id }),
                false,
            );
            a11y_button(
                &mut nodes,
                if self.model.bridge_first_tube.is_some() {
                    self.text("Select Parallel Tube", "选择平行管子")
                } else {
                    self.text("Add Bridge", "添加吊桥")
                },
                json!({ "type": "ADD_BRIDGE", "tubeId": id }),
                false,
            );
            a11y_button(
                &mut nodes,
                self.text("Delete Tube", "删除管子"),
                json!({ "type": "DELETE_SELECTED" }),
                false,
            );
        } else if self.selected_corner().is_some() {
            let id = selected_id.clone().unwrap_or_default();
            a11y_button(
                &mut nodes,
                self.text("Flip Direction", "翻转方向"),
                json!({ "type": "FLIP_CORNER", "cornerId": id }),
                false,
            );
            a11y_button(
                &mut nodes,
                self.text("Delete Corner", "删除拐角"),
                json!({ "type": "DELETE_SELECTED" }),
                false,
            );
        } else if let Some(slide) = self.selected_slide().cloned() {
            let id = selected_id.clone().unwrap_or_default();
            for (_, hex, _) in COLORS {
                a11y_button(
                    &mut nodes,
                    self.color_name_from_hex(hex),
                    json!({ "type": "EDIT_SLIDE_COLOR", "slideId": id, "color": hex }),
                    false,
                );
            }
            a11y_button(
                &mut nodes,
                self.text("Flip Direction", "翻转方向"),
                json!({ "type": "FLIP_SLIDE", "slideId": id }),
                false,
            );
            a11y_button(
                &mut nodes,
                self.text("Delete Slide", "删除滑梯"),
                json!({ "type": "DELETE_SELECTED" }),
                false,
            );
            let _ = slide;
        } else if let Some(_bridge) = self.selected_bridge().cloned() {
            let id = selected_id.clone().unwrap_or_default();
            for (_, hex, _) in COLORS {
                a11y_button(
                    &mut nodes,
                    self.color_name_from_hex(hex),
                    json!({ "type": "EDIT_BRIDGE_COLOR", "bridgeId": id, "color": hex }),
                    false,
                );
            }
            a11y_button(
                &mut nodes,
                self.text("Delete Bridge", "删除吊桥"),
                json!({ "type": "DELETE_SELECTED" }),
                false,
            );
        } else if let Some(panel) = self.selected_panel().cloned() {
            let id = selected_id.clone().unwrap_or_default();
            for (_, hex, _) in COLORS {
                a11y_button(
                    &mut nodes,
                    self.color_name_from_hex(hex),
                    json!({ "type": "EDIT_PANEL_COLOR", "panelId": id, "color": hex }),
                    false,
                );
            }
            for (key, en, zh) in MATERIALS {
                a11y_button(
                    &mut nodes,
                    self.text(en, zh),
                    json!({ "type": "SET_PANEL_MATERIAL", "panelId": id, "material": key }),
                    false,
                );
            }
            if panel.material.as_deref() == Some("rainbow") {
                a11y_button(
                    &mut nodes,
                    &match self.language {
                        Language::En => format!(
                            "Stripes: {}",
                            if panel.rainbow_vertical.unwrap_or(false) {
                                "Vertical"
                            } else {
                                "Horizontal"
                            }
                        ),
                        Language::Zh => format!(
                            "条纹方向：{}",
                            if panel.rainbow_vertical.unwrap_or(false) {
                                "竖直"
                            } else {
                                "水平"
                            }
                        ),
                    },
                    json!({ "type": "TOGGLE_RAINBOW_DIR", "panelId": id }),
                    false,
                );
            }
            a11y_button(
                &mut nodes,
                self.text("Flip Side", "翻转朝向"),
                json!({ "type": "FLIP_PANEL", "panelId": id }),
                false,
            );
            a11y_button(
                &mut nodes,
                self.text("Delete Panel", "删除面板"),
                json!({ "type": "DELETE_SELECTED" }),
                false,
            );
        }

        if !self.preview && self.filesystem_supported {
            if let Some(name) = &self.linked_file {
                nodes.push(json!({ "role": "text", "label": name }));
            } else {
                a11y_command(
                    &mut nodes,
                    self.text("New file…", "新建文件…"),
                    "file-new",
                    false,
                );
                a11y_command(
                    &mut nodes,
                    self.text("Open file…", "打开文件…"),
                    "file-open",
                    false,
                );
            }
        }
        a11y_command(
            &mut nodes,
            self.text("Import", "导入"),
            "file-import",
            false,
        );
        a11y_command(
            &mut nodes,
            self.text("Export QDF", "导出 QDF"),
            "file-export-qdf",
            false,
        );
        a11y_command(
            &mut nodes,
            self.text("Export JSON", "导出 JSON"),
            "file-export-json",
            false,
        );
        a11y_command(
            &mut nodes,
            self.text("Clear All", "清空全部"),
            "file-clear",
            false,
        );
        if self.confirm_clear {
            a11y_command(
                &mut nodes,
                self.text("Cancel", "取消"),
                "clear-cancel",
                false,
            );
            a11y_command(
                &mut nodes,
                self.text("Confirm", "确认"),
                "clear-confirm",
                false,
            );
        }

        a11y_command(&mut nodes, "+", "zoom-in", false);
        a11y_command(&mut nodes, "−", "zoom-out", false);
        if self.touch_device {
            a11y_command(
                &mut nodes,
                if self.viewport.touch_selection_mode() {
                    self.text("Exit selection", "退出框选")
                } else {
                    self.text("Box select", "框选模式")
                },
                "box-select",
                false,
            );
        }
        let has_pivot = selected_id.as_deref().is_some_and(|id| {
            self.model.design.tubes.iter().any(|item| item.id == id)
                || self
                    .model
                    .design
                    .connectors
                    .iter()
                    .any(|item| item.id == id)
                || self.model.design.panels.iter().any(|item| item.id == id)
        });
        if has_pivot {
            a11y_command(&mut nodes, "Set as Pivot", "pivot", false);
        }

        a11y_command(
            &mut nodes,
            &format!(
                "{} {}",
                self.text("Parts List", "零件清单"),
                if self.parts_collapsed { "▸" } else { "▾" }
            ),
            "parts-toggle",
            false,
        );
        if !self.parts_collapsed {
            for group in &self.parts.tube_groups {
                a11y_row(
                    &mut nodes,
                    format!("{}cm ×{}", group.length, group.count),
                    json!({ "type": "SET_HIGHLIGHT", "ids": group.ids }),
                );
                for row in &group.colors {
                    a11y_row(
                        &mut nodes,
                        format!("{}×{}", self.color_name(&row.color), row.count),
                        json!({ "type": "SET_HIGHLIGHT", "ids": row.ids }),
                    );
                }
            }
            for group in &self.parts.connector_groups {
                a11y_row(
                    &mut nodes,
                    format!("{}×{}", self.connector_label(&group.key), group.count),
                    json!({ "type": "SET_HIGHLIGHT", "ids": group.ids }),
                );
            }
            if !self.parts.corner_ids.is_empty() {
                a11y_row(
                    &mut nodes,
                    format!(
                        "{}×{}",
                        self.text("45° Corner", "45° 拐角"),
                        self.parts.corner_ids.len()
                    ),
                    json!({ "type": "SET_HIGHLIGHT", "ids": self.parts.corner_ids }),
                );
            }
            for group in &self.parts.panel_groups {
                a11y_row(
                    &mut nodes,
                    format!("{}×{}", group.size, group.count),
                    json!({ "type": "SET_HIGHLIGHT", "ids": group.ids }),
                );
                for (color, count, ids) in &group.colors {
                    a11y_row(
                        &mut nodes,
                        format!("{}×{count}", self.color_name_from_hex(color)),
                        json!({ "type": "SET_HIGHLIGHT", "ids": ids }),
                    );
                }
            }
        }

        if let Ok(text) = serde_json::to_string(&Value::Array(nodes)) {
            self.browser.publish_a11y(&text);
        }
    }

    fn toast(&mut self, key: &str) {
        self.dispatch(json!({ "type": "SET_TOAST", "message": key }));
    }

    fn toast_owned(&mut self, message: String) {
        self.dispatch(json!({ "type": "SET_TOAST", "message": message }));
    }

    fn process_browser_events(&mut self) {
        while let Some(command) = self.browser.take_command() {
            self.handle_command(&command);
        }
        while let Some(action) = self.browser.take_action() {
            self.dispatch(action);
        }
        while let Some(event) = self.browser.poll() {
            match event {
                BrowserEvent::Import(payload) => self.import_payload(payload, false),
                BrowserEvent::Linked(payload) => self.import_payload(payload, true),
                BrowserEvent::LinkedSaved(name) => {
                    self.linked_file = Some(name.clone());
                    self.autosave_status = AutoSaveStatus::Saved;
                    self.toast_owned(
                        self.text("Auto-saving to", "正在自动保存到").to_owned()
                            + " \""
                            + &name
                            + "\"",
                    );
                }
                BrowserEvent::LinkedWrite(written) => {
                    self.autosave_status = if written {
                        AutoSaveStatus::Saved
                    } else {
                        AutoSaveStatus::Error
                    };
                }
                BrowserEvent::Error(error) => {
                    self.toast_owned(
                        self.text("Import failed: ", "导入失败：").to_owned() + &error,
                    );
                }
            }
        }
    }

    fn handle_command(&mut self, command: &Value) {
        let Some(kind) = command.get("type").and_then(Value::as_str) else {
            return;
        };
        match kind {
            "toggle-language" => {
                self.language = match self.language {
                    Language::En => Language::Zh,
                    Language::Zh => Language::En,
                };
                save_language(self.language);
            }
            "file-new" => {
                if let Ok(text) = self.design_json_text() {
                    self.autosave_status = AutoSaveStatus::Saving;
                    self.browser.link_save_file(&text);
                }
            }
            "file-open" => self.browser.open_linked_file(),
            "file-import" => self.browser.pick_file(),
            "file-export-qdf" => self.export_qdf(),
            "file-export-json" => self.export_json(),
            "file-clear" => self.confirm_clear = true,
            "clear-confirm" => {
                self.dispatch(json!({ "type": "CLEAR" }));
                self.confirm_clear = false;
            }
            "clear-cancel" => self.confirm_clear = false,
            "zoom-in" => self.viewport.zoom_in(),
            "zoom-out" => self.viewport.zoom_out(),
            "box-select" => self.viewport.toggle_touch_selection(),
            "pivot" => {
                if let Some(id) = self.model.selected_id.as_deref() {
                    self.viewport.set_pivot(&self.model.design, id);
                }
            }
            "parts-toggle" => self.parts_collapsed = !self.parts_collapsed,
            _ => {}
        }
    }

    fn update_autosave(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|input| input.time);
        if self.autosave_pending {
            self.autosave_pending = false;
            if self.linked_file.is_some() {
                self.autosave_deadline = Some(now + 0.6);
            }
        }
        let Some(deadline) = self.autosave_deadline else {
            return;
        };
        if now >= deadline {
            self.autosave_deadline = None;
            if let Ok(text) = self.design_json_text() {
                self.autosave_status = AutoSaveStatus::Saving;
                self.browser.write_linked_file(&text);
            }
        } else {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(deadline - now));
        }
    }

    fn import_payload(&mut self, payload: FilePayload, linked: bool) {
        let trimmed = payload.text.trim();
        let looks_json = trimmed.starts_with('{')
            || trimmed.starts_with('[')
            || payload.name.to_ascii_lowercase().ends_with(".json");
        let design = if looks_json {
            serde_json::from_str::<Value>(trimmed).map_err(|error| error.to_string())
        } else {
            quadro_core::port::parse_qdf(payload.text.clone())
        };
        match design {
            Ok(Value::Array(_)) => {
                self.dispatch(json!({ "type": "SET_DESIGN", "design": {} }));
                if linked {
                    self.linked_file = Some(payload.name.clone());
                    self.autosave_status = AutoSaveStatus::Saved;
                }
                self.toast_owned(if linked {
                    self.text("Opened & auto-saving to", "已打开并自动保存到")
                        .to_owned()
                        + " \""
                        + &payload.name
                        + "\""
                } else {
                    self.text("Imported ", "已导入 ").to_owned() + &payload.name
                });
            }
            Ok(design) if design.is_object() => {
                self.dispatch(json!({ "type": "SET_DESIGN", "design": design }));
                if linked {
                    self.linked_file = Some(payload.name.clone());
                    self.autosave_status = AutoSaveStatus::Saved;
                }
                self.toast_owned(if linked {
                    self.text("Opened & auto-saving to", "已打开并自动保存到")
                        .to_owned()
                        + " \""
                        + &payload.name
                        + "\""
                } else {
                    self.text("Imported ", "已导入 ").to_owned() + &payload.name
                });
            }
            Ok(_) => self.toast_owned(
                self.text("unrecognized file format", "无法识别的文件格式")
                    .to_owned(),
            ),
            Err(error) => {
                self.toast_owned(self.text("Import failed: ", "导入失败：").to_owned() + &error)
            }
        }
    }

    fn design_json_text(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self.state.get("design").unwrap_or(&Value::Null))
            .map_err(|error| error.to_string())
    }

    fn export_json(&self) {
        if let Ok(text) = self.design_json_text() {
            self.browser
                .download(&text, "design.json", "application/json");
        }
    }

    fn export_qdf(&mut self) {
        let design = self
            .state
            .get("design")
            .cloned()
            .unwrap_or_else(|| json!({}));
        match quadro_core::port::design_to_qdf_result(design) {
            Ok(result) => {
                let text = result
                    .get("text")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                self.browser.download(text, "design.qdf", "text/plain");
                let skipped = result.get("skipped").and_then(Value::as_f64).unwrap_or(0.0) as usize;
                let mut dropped = Vec::new();
                if skipped > 0 {
                    dropped.push(format!(
                        "{} {}",
                        skipped,
                        self.text("curved tube(s)", "根弯管")
                    ));
                }
                if !self.model.design.panels.is_empty() {
                    dropped.push(format!(
                        "{} {}",
                        self.model.design.panels.len(),
                        self.text("panel(s)", "个面板")
                    ));
                }
                if !self.model.design.slides.is_empty() {
                    dropped.push(format!(
                        "{} {}",
                        self.model.design.slides.len(),
                        self.text("slide(s)", "个滑梯")
                    ));
                }
                if !dropped.is_empty() {
                    self.toast_owned(format!(
                        "{} {}. {}",
                        self.text("QDF is standard-only — dropped", "QDF 仅支持标准件——已丢弃"),
                        dropped.join(", "),
                        self.text(
                            "Use Export JSON to keep everything.",
                            "用「导出 JSON」保留全部内容。"
                        )
                    ));
                }
            }
            Err(error) => self.toast_owned(error),
        }
    }

    fn create_tube(&mut self, connector_id: &str, direction: [f64; 3]) {
        let action = if self.model.diagonal {
            json!({
                "type": "ADD_CORNER",
                "connectorId": connector_id,
                "direction": direction,
            })
        } else if self.model.curved {
            let curve_end = if direction[1].abs() > 0.5 {
                [1.0, 0.0, 0.0]
            } else {
                [0.0, 1.0, 0.0]
            };
            json!({
                "type": "ADD_TUBE",
                "connectorId": connector_id,
                "direction": direction,
                "curveEnd": curve_end,
            })
        } else {
            json!({
                "type": "ADD_TUBE",
                "connectorId": connector_id,
                "direction": direction,
            })
        };
        self.dispatch(action);
    }

    fn handle_viewport_action(&mut self, action: ViewportAction) {
        match action {
            ViewportAction::Select { id, additive } => {
                let tube_click = id
                    .as_ref()
                    .is_some_and(|id| self.model.design.tubes.iter().any(|tube| tube.id == *id));
                if tube_click && !additive && self.model.panel_first_tube.is_some() {
                    let tube_id = id.unwrap_or_default();
                    self.dispatch(json!({ "type": "ADD_PANEL", "tubeId": tube_id }));
                } else if tube_click && !additive && self.model.slide_first_tube.is_some() {
                    let tube_id = id.unwrap_or_default();
                    self.dispatch(json!({ "type": "ADD_SLIDE", "tubeId": tube_id }));
                } else if tube_click && !additive && self.model.bridge_first_tube.is_some() {
                    let tube_id = id.unwrap_or_default();
                    self.dispatch(json!({ "type": "ADD_BRIDGE", "tubeId": tube_id }));
                } else {
                    self.dispatch(json!({ "type": "SELECT", "id": id, "additive": additive }));
                }
            }
            ViewportAction::SelectMany { ids, additive } => {
                self.dispatch(json!({
                    "type": "SELECT_MANY",
                    "ids": ids,
                    "additive": additive,
                }));
            }
            ViewportAction::AddDirection {
                connector_id,
                direction,
            } => {
                self.create_tube(&connector_id, direction);
            }
            ViewportAction::DeleteSelected => {
                self.dispatch(json!({ "type": "DELETE_SELECTED" }));
            }
            ViewportAction::CommitDesign { design } => {
                self.dispatch(json!({ "type": "COMMIT_DESIGN", "design": design }));
            }
        }
    }

    fn selected_connector(&self) -> Option<&crate::model::ConnectorView> {
        let id = self.model.selected_id.as_deref()?;
        self.model
            .design
            .connectors
            .iter()
            .find(|connector| connector.id == id)
    }

    fn selected_tube(&self) -> Option<&crate::model::TubeView> {
        let id = self.model.selected_id.as_deref()?;
        self.model.design.tubes.iter().find(|tube| tube.id == id)
    }

    fn selected_corner(&self) -> Option<&crate::model::CornerView> {
        let id = self.model.selected_id.as_deref()?;
        self.model
            .design
            .corners
            .iter()
            .find(|corner| corner.id == id)
    }

    fn selected_slide(&self) -> Option<&crate::model::SlideView> {
        let id = self.model.selected_id.as_deref()?;
        self.model.design.slides.iter().find(|slide| slide.id == id)
    }

    fn selected_bridge(&self) -> Option<&crate::model::BridgeView> {
        let id = self.model.selected_id.as_deref()?;
        self.model
            .design
            .bridges
            .iter()
            .find(|bridge| bridge.id == id)
    }

    fn selected_panel(&self) -> Option<&crate::model::PanelView> {
        let id = self.model.selected_id.as_deref()?;
        self.model.design.panels.iter().find(|panel| panel.id == id)
    }

    fn is_endpoint_connector(&self, connector_id: &str) -> bool {
        let Some(connector) = self
            .model
            .design
            .connectors
            .iter()
            .find(|connector| connector.id == connector_id)
        else {
            return false;
        };
        let key = point_key(connector.position);
        let tube_count = self
            .model
            .design
            .tubes
            .iter()
            .filter(|tube| point_key(tube.position) == key || point_key(tube.far_point()) == key)
            .count();
        let bent = self
            .model
            .design
            .corners
            .iter()
            .any(|corner| point_key(corner.joint_pos) == key);
        tube_count == 1 && !bent
    }

    fn draw_toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(egui::RichText::new("QUADRO").strong().size(18.0));
                ui.label(
                    egui::RichText::new(self.text("Designer", "攀爬架设计器"))
                        .color(Color32::from_gray(200))
                        .size(11.0),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                if ui
                    .small_button(self.text("中文", "EN"))
                    .on_hover_text("Switch language / 切换语言")
                    .clicked()
                {
                    self.language = match self.language {
                        Language::En => Language::Zh,
                        Language::Zh => Language::En,
                    };
                    save_language(self.language);
                    self.publish_test_state();
                }
                github_button(ui, self.text("View source on GitHub", "在 GitHub 查看源码"));
            });
        });
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(self.text(
                "Left-drag: box select · Right-drag: rotate · Middle-drag: pan · Wheel: zoom · Alt: free move",
                "左键拖动框选 · 右键旋转 · 中键平移 · 滚轮缩放 · Alt 自由移动",
            ))
            .color(MUTED)
            .size(10.0),
        );
        ui.add_space(14.0);

        ui.columns(2, |columns| {
            let can_undo = self
                .state
                .get("past")
                .and_then(Value::as_array)
                .is_some_and(|items| !items.is_empty());
            let can_redo = self
                .state
                .get("future")
                .and_then(Value::as_array)
                .is_some_and(|items| !items.is_empty());
            let undo = columns[0].add_enabled(
                can_undo,
                egui::Button::new(format!("↶ {}", self.text("Undo", "撤销"))),
            );
            crate::acceptance::record("undo", undo.rect);
            if undo.clicked() {
                self.dispatch(json!({ "type": "UNDO" }));
            }
            let redo = columns[1].add_enabled(
                can_redo,
                egui::Button::new(format!("↷ {}", self.text("Redo", "重做"))),
            );
            crate::acceptance::record("redo", redo.rect);
            if redo.clicked() {
                self.dispatch(json!({ "type": "REDO" }));
            }
        });

        section(ui, self.text("Color", "颜色"), |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for (name, _, color) in COLORS {
                    let selected = self.model.selected_color == name;
                    let response = ui.add(
                        egui::Button::new("")
                            .fill(color)
                            .min_size(egui::vec2(34.0, 34.0))
                            .stroke(Stroke::new(
                                if selected { 2.0 } else { 1.0 },
                                if selected {
                                    Color32::WHITE
                                } else {
                                    Color32::from_gray(60)
                                },
                            )),
                    );
                    crate::acceptance::record(&format!("color:{name}"), response.rect);
                    if response.clicked() {
                        self.dispatch(json!({ "type": "SET_COLOR", "color": name }));
                    }
                }
                let selected = self.model.selected_color == "random";
                let response = random_color_button(ui, selected);
                crate::acceptance::record("color:random", response.rect);
                if response
                    .on_hover_text(self.text("Random", "随机颜色"))
                    .clicked()
                {
                    self.dispatch(json!({ "type": "SET_COLOR", "color": "random" }));
                }
            });
        });

        section(ui, self.text("Tube Length", "管子长度"), |ui| {
            ui.columns(3, |columns| {
                for (index, length) in LENGTHS.into_iter().enumerate() {
                    let selected = self.model.selected_length == f64::from(length);
                    let response = columns[index].add_sized(
                        [64.0, 27.0],
                        egui::Button::new(format!("{length}cm")).selected(selected),
                    );
                    crate::acceptance::record(&format!("length:{length}"), response.rect);
                    if response.clicked() {
                        self.dispatch(json!({ "type": "SET_LENGTH", "length": length }));
                    }
                }
            });
        });

        let connector_id = self.selected_connector().map(|item| item.id.clone());
        if let Some(connector_id) = connector_id {
            section(ui, self.text("Connector", "连接件"), |ui| {
                let endpoint = self.is_endpoint_connector(&connector_id);
                if endpoint {
                    let label = if self.model.diagonal {
                        self.text("Pick a direction…", "选择方向…")
                    } else {
                        self.text("Add 45° Corner", "添加 45° 拐角")
                    };
                    if ui
                        .add_sized(
                            [ui.available_width(), 28.0],
                            egui::Button::new(label).fill(if self.model.diagonal {
                                ACCENT
                            } else {
                                Color32::from_rgb(55, 65, 81)
                            }),
                        )
                        .clicked()
                    {
                        self.dispatch(json!({ "type": "TOGGLE_DIAGONAL" }));
                    }
                }
                let mut curved = self.model.curved;
                if ui
                    .checkbox(
                        &mut curved,
                        self.text("Curved (Half-circle)", "弯管（半圆）"),
                    )
                    .changed()
                {
                    self.dispatch(json!({ "type": "TOGGLE_CURVED" }));
                }
            });
        }

        if self.model.selected_ids.len() > 1 {
            section(
                ui,
                &match self.language {
                    Language::En => format!("{} selected", self.model.selected_ids.len()),
                    Language::Zh => format!("已选 {} 个", self.model.selected_ids.len()),
                },
                |ui| {
                    if !self.preview {
                        ui.label(
                            egui::RichText::new(self.text(
                                "Drag the colored arrows in the scene to move selected assemblies together.",
                                "拖动场景中的彩色箭头，把选中的组件整体移动。",
                            ))
                            .color(MUTED)
                            .size(11.0),
                        );
                    }
                    if ui
                        .add_sized(
                            [ui.available_width(), 30.0],
                            egui::Button::new(match self.language {
                                Language::En => {
                                    format!("Delete {} items", self.model.selected_ids.len())
                                }
                                Language::Zh => {
                                    format!("删除 {} 个", self.model.selected_ids.len())
                                }
                            })
                            .fill(Color32::from_rgb(185, 28, 28)),
                        )
                        .clicked()
                    {
                        self.dispatch(json!({ "type": "DELETE_SELECTED" }));
                    }
                },
            );
        }

        self.draw_selected_object(ui);

        let remaining = ui.available_height() - 250.0;
        if remaining > 0.0 {
            ui.add_space(remaining);
        }

        if !self.preview {
            self.draw_autosave(ui);
        }

        section(ui, self.text("File", "文件"), |ui| {
            ui.vertical(|ui| {
                if observed_file_button(
                    ui,
                    "file:import",
                    self.text("Import", "导入"),
                    Color32::from_rgb(55, 65, 81),
                ) {
                    self.browser.pick_file();
                }
                if observed_file_button(
                    ui,
                    "file:export-qdf",
                    self.text("Export QDF", "导出 QDF"),
                    Color32::from_rgb(55, 65, 81),
                ) {
                    self.export_qdf();
                }
                if observed_file_button(
                    ui,
                    "file:export-json",
                    self.text("Export JSON", "导出 JSON"),
                    Color32::from_rgb(55, 65, 81),
                ) {
                    self.export_json();
                }
                if observed_file_button(
                    ui,
                    "file:clear",
                    self.text("Clear All", "清空全部"),
                    Color32::from_rgb(127, 29, 29),
                ) {
                    self.confirm_clear = true;
                }
            });
        });
    }

    fn draw_autosave(&mut self, ui: &mut egui::Ui) {
        section(
            ui,
            self.text("Auto-save to Disk", "自动保存到磁盘"),
            |ui| {
                if !self.filesystem_supported {
                    ui.label(
                        egui::RichText::new(self.text(
                            "Unavailable here. Open via localhost in Chrome/Edge (not a LAN IP over http). Use Export JSON to save manually.",
                            "此环境不可用。请在 Chrome/Edge 中通过 localhost 打开（不要用局域网 IP 的 http）。可用「导出 JSON」手动保存。",
                        ))
                        .color(Color32::from_rgb(75, 85, 99))
                        .size(10.0),
                    );
                    return;
                }
                if let Some(name) = &self.linked_file {
                    let (label, color) = match self.autosave_status {
                        AutoSaveStatus::Saving => {
                            (self.text("saving…", "保存中…"), Color32::from_gray(156))
                        }
                        AutoSaveStatus::Saved => (
                            self.text("saved ✓", "已保存 ✓"),
                            Color32::from_rgb(74, 222, 128),
                        ),
                        AutoSaveStatus::Error => {
                            (self.text("error", "错误"), Color32::from_rgb(248, 113, 113))
                        }
                        AutoSaveStatus::Idle => ("", Color32::from_gray(75)),
                    };
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(name)
                                .color(Color32::from_gray(209))
                                .size(11.0),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(egui::RichText::new(label).color(color).size(11.0));
                        });
                    });
                } else {
                    if observed_file_button(
                        ui,
                        "file:new",
                        self.text("New file…", "新建文件…"),
                        Color32::from_rgb(30, 64, 175),
                    ) && let Ok(text) = self.design_json_text()
                    {
                        self.autosave_status = AutoSaveStatus::Saving;
                        self.browser.link_save_file(&text);
                    }
                    if observed_file_button(
                        ui,
                        "file:open",
                        self.text("Open file…", "打开文件…"),
                        Color32::from_rgb(55, 65, 81),
                    ) {
                        self.browser.open_linked_file();
                    }
                }
            },
        );
    }

    fn draw_selected_object(&mut self, ui: &mut egui::Ui) {
        let Some(selected_id) = self.model.selected_id.clone() else {
            return;
        };
        if let Some(tube) = self.selected_tube().cloned() {
            section(ui, self.text("Edit Tube", "编辑管子"), |ui| {
                self.draw_color_edit(ui, true, Some(&tube.color), |color, this| {
                    this.dispatch(json!({
                        "type": "EDIT_TUBE_COLOR",
                        "tubeId": selected_id,
                        "color": color,
                    }));
                });
                if tube.curved.unwrap_or(false) {
                    ui.columns(2, |columns| {
                        if columns[0]
                            .button(self.text("↺ Left 90°", "↺ 左转 90°"))
                            .clicked()
                        {
                            self.dispatch(json!({
                                "type": "ROTATE_CURVE",
                                "tubeId": selected_id,
                                "direction": -1,
                            }));
                        }
                        if columns[1]
                            .button(self.text("↻ Right 90°", "↻ 右转 90°"))
                            .clicked()
                        {
                            self.dispatch(json!({
                                "type": "ROTATE_CURVE",
                                "tubeId": selected_id,
                                "direction": 1,
                            }));
                        }
                    });
                }
                if ui
                    .add_sized(
                        [ui.available_width(), 28.0],
                        egui::Button::new(if self.model.panel_first_tube.is_some() {
                            self.text("Select 2nd Tube", "选择第二根管子")
                        } else {
                            self.text("Add Panel", "添加面板")
                        })
                        .fill(Color32::from_rgb(146, 64, 14)),
                    )
                    .clicked()
                {
                    self.dispatch(json!({ "type": "ADD_PANEL", "tubeId": selected_id }));
                }
                if ui
                    .add_sized(
                        [ui.available_width(), 28.0],
                        egui::Button::new(if self.model.slide_first_tube.is_some() {
                            self.text("Select Vertical Tube", "选择竖直管子")
                        } else {
                            self.text("Add Slide", "添加滑梯")
                        })
                        .fill(Color32::from_rgb(15, 118, 110)),
                    )
                    .clicked()
                {
                    self.dispatch(json!({ "type": "ADD_SLIDE", "tubeId": selected_id }));
                }
                if ui
                    .add_sized(
                        [ui.available_width(), 28.0],
                        egui::Button::new(if self.model.bridge_first_tube.is_some() {
                            self.text("Select Parallel Tube", "选择平行管子")
                        } else {
                            self.text("Add Bridge", "添加吊桥")
                        })
                        .fill(Color32::from_rgb(120, 53, 15)),
                    )
                    .clicked()
                {
                    self.dispatch(json!({ "type": "ADD_BRIDGE", "tubeId": selected_id }));
                }
                if ui
                    .add_sized(
                        [ui.available_width(), 30.0],
                        egui::Button::new(self.text("Delete Tube", "删除管子"))
                            .fill(Color32::from_rgb(185, 28, 28)),
                    )
                    .clicked()
                {
                    self.dispatch(json!({ "type": "DELETE_SELECTED" }));
                }
            });
        } else if self.selected_corner().is_some() {
            section(ui, self.text("Edit Corner", "编辑拐角"), |ui| {
                if ui.button(self.text("Flip Direction", "翻转方向")).clicked() {
                    self.dispatch(json!({
                        "type": "FLIP_CORNER",
                        "cornerId": selected_id,
                    }));
                }
                if ui
                    .add_sized(
                        [ui.available_width(), 30.0],
                        egui::Button::new(self.text("Delete Corner", "删除拐角"))
                            .fill(Color32::from_rgb(185, 28, 28)),
                    )
                    .clicked()
                {
                    self.dispatch(json!({ "type": "DELETE_SELECTED" }));
                }
            });
        } else if let Some(slide) = self.selected_slide().cloned() {
            section(ui, self.text("Edit Slide", "编辑滑梯"), |ui| {
                self.draw_color_edit(ui, false, Some(&slide.color), |color, this| {
                    this.dispatch(json!({
                        "type": "EDIT_SLIDE_COLOR",
                        "slideId": selected_id,
                        "color": color,
                    }));
                });
                if ui.button(self.text("Flip Direction", "翻转方向")).clicked() {
                    self.dispatch(json!({ "type": "FLIP_SLIDE", "slideId": selected_id }));
                }
                if ui
                    .add_sized(
                        [ui.available_width(), 30.0],
                        egui::Button::new(self.text("Delete Slide", "删除滑梯"))
                            .fill(Color32::from_rgb(185, 28, 28)),
                    )
                    .clicked()
                {
                    self.dispatch(json!({ "type": "DELETE_SELECTED" }));
                }
            });
        } else if let Some(bridge) = self.selected_bridge().cloned() {
            section(ui, self.text("Edit Bridge", "编辑吊桥"), |ui| {
                self.draw_color_edit(ui, false, Some(&bridge.color), |color, this| {
                    this.dispatch(json!({
                        "type": "EDIT_BRIDGE_COLOR",
                        "bridgeId": selected_id,
                        "color": color,
                    }));
                });
                if ui
                    .add_sized(
                        [ui.available_width(), 30.0],
                        egui::Button::new(self.text("Delete Bridge", "删除吊桥"))
                            .fill(Color32::from_rgb(185, 28, 28)),
                    )
                    .clicked()
                {
                    self.dispatch(json!({ "type": "DELETE_SELECTED" }));
                }
            });
        } else if let Some(panel) = self.selected_panel().cloned() {
            section(ui, self.text("Edit Panel", "编辑面板"), |ui| {
                self.draw_color_edit(ui, false, Some(&panel.color), |color, this| {
                    this.dispatch(json!({
                        "type": "EDIT_PANEL_COLOR",
                        "panelId": selected_id,
                        "color": color,
                    }));
                });
                ui.columns(3, |columns| {
                    for (index, (key, en, zh)) in MATERIALS.into_iter().enumerate() {
                        let active = panel.material.as_deref().unwrap_or("solid") == key;
                        if columns[index % 3]
                            .selectable_label(active, self.text(en, zh))
                            .clicked()
                        {
                            self.dispatch(json!({
                                "type": "SET_PANEL_MATERIAL",
                                "panelId": selected_id,
                                "material": key,
                            }));
                        }
                    }
                });
                if panel.material.as_deref() == Some("rainbow")
                    && ui
                        .button(match self.language {
                            Language::En => format!(
                                "Stripes: {}",
                                if panel.rainbow_vertical.unwrap_or(false) {
                                    "Vertical"
                                } else {
                                    "Horizontal"
                                }
                            ),
                            Language::Zh => format!(
                                "条纹方向：{}",
                                if panel.rainbow_vertical.unwrap_or(false) {
                                    "竖直"
                                } else {
                                    "水平"
                                }
                            ),
                        })
                        .clicked()
                {
                    self.dispatch(json!({
                        "type": "TOGGLE_RAINBOW_DIR",
                        "panelId": selected_id,
                    }));
                }
                if ui.button(self.text("Flip Side", "翻转朝向")).clicked() {
                    self.dispatch(json!({ "type": "FLIP_PANEL", "panelId": selected_id }));
                }
                if ui
                    .add_sized(
                        [ui.available_width(), 30.0],
                        egui::Button::new(self.text("Delete Panel", "删除面板"))
                            .fill(Color32::from_rgb(185, 28, 28)),
                    )
                    .clicked()
                {
                    self.dispatch(json!({ "type": "DELETE_SELECTED" }));
                }
            });
        }
    }

    fn draw_color_edit(
        &mut self,
        ui: &mut egui::Ui,
        names: bool,
        active: Option<&str>,
        mut apply: impl FnMut(&'static str, &mut Self),
    ) {
        ui.horizontal(|ui| {
            for (name, hex, color) in COLORS {
                let value = if names { name } else { hex };
                let selected = active == Some(value);
                if ui
                    .add(
                        egui::Button::new("")
                            .fill(color)
                            .min_size(egui::vec2(26.0, 26.0))
                            .stroke(Stroke::new(
                                if selected { 2.0 } else { 1.0 },
                                if selected {
                                    Color32::WHITE
                                } else {
                                    Color32::from_gray(60)
                                },
                            )),
                    )
                    .clicked()
                {
                    apply(if names { name } else { hex }, self);
                }
            }
        });
    }

    fn draw_parts(&mut self, ui: &mut egui::Ui) {
        let narrow = ui.ctx().content_rect().width() < 768.0;
        if narrow {
            let label = format!(
                "{} {}",
                self.text("Parts List", "零件清单"),
                if self.parts_collapsed { "▸" } else { "▾" }
            );
            if ui
                .add_sized(
                    [ui.available_width(), 32.0],
                    egui::Button::new(label).fill(Color32::TRANSPARENT),
                )
                .clicked()
            {
                self.parts_collapsed = !self.parts_collapsed;
            }
            if self.parts_collapsed {
                return;
            }
        } else {
            ui.heading(self.text("Parts List", "零件清单"));
        }
        ui.add_space(8.0);
        if !self.parts.tube_groups.is_empty() {
            ui.label(
                egui::RichText::new(format!(
                    "{} ({})",
                    self.text("Tubes", "管子"),
                    self.model.design.tubes.len()
                ))
                .strong(),
            );
            for group in self.parts.tube_groups.clone() {
                let ids = group.ids.clone();
                if part_row(
                    ui,
                    &format!("{}cm", group.length),
                    group.count,
                    is_highlighted(&self.model.highlighted_ids, &ids),
                )
                .clicked()
                {
                    self.dispatch(json!({ "type": "SET_HIGHLIGHT", "ids": ids }));
                }
                for color in group.colors.clone() {
                    let ids = color.ids.clone();
                    ui.horizontal(|ui| {
                        ui.add_space(12.0);
                        let (rect, _) =
                            ui.allocate_exact_size(egui::vec2(9.0, 9.0), egui::Sense::hover());
                        ui.painter().circle_filled(
                            rect.center(),
                            4.0,
                            color_from_name(&color.color),
                        );
                        if ui
                            .selectable_label(
                                is_highlighted(&self.model.highlighted_ids, &ids),
                                self.color_name(&color.color),
                            )
                            .clicked()
                        {
                            self.dispatch(json!({
                                "type": "SET_HIGHLIGHT",
                                "ids": ids,
                            }));
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(format!("×{}", color.count));
                        });
                    });
                }
            }
        }
        ui.add_space(10.0);
        if !self.parts.connector_groups.is_empty() || !self.parts.corner_ids.is_empty() {
            ui.label(
                egui::RichText::new(format!(
                    "{} ({})",
                    self.text("Connectors", "连接件"),
                    self.model.design.connectors.len() + self.model.design.corners.len()
                ))
                .strong(),
            );
            for group in self.parts.connector_groups.clone() {
                let ids = group.ids.clone();
                if connector_part_row(
                    ui,
                    &self.connector_label(&group.key),
                    group.count,
                    is_highlighted(&self.model.highlighted_ids, &ids),
                    &group.directions,
                )
                .clicked()
                {
                    self.dispatch(json!({ "type": "SET_HIGHLIGHT", "ids": ids }));
                }
            }
            if !self.parts.corner_ids.is_empty() {
                let ids = self.parts.corner_ids.clone();
                if part_row(
                    ui,
                    &format!("⤹ {}", self.text("45° Corner", "45° 拐角")),
                    ids.len(),
                    is_highlighted(&self.model.highlighted_ids, &ids),
                )
                .clicked()
                {
                    self.dispatch(json!({ "type": "SET_HIGHLIGHT", "ids": ids }));
                }
            }
        }
        ui.add_space(10.0);
        if !self.parts.panel_groups.is_empty() {
            ui.label(
                egui::RichText::new(format!(
                    "{} ({})",
                    self.text("Panels", "面板"),
                    self.model.design.panels.len()
                ))
                .strong(),
            );
            for group in self.parts.panel_groups.clone() {
                let ids = group.ids.clone();
                if part_row(
                    ui,
                    &group.size,
                    group.count,
                    is_highlighted(&self.model.highlighted_ids, &ids),
                )
                .clicked()
                {
                    self.dispatch(json!({ "type": "SET_HIGHLIGHT", "ids": ids }));
                }
                for (color, count, ids) in group.colors {
                    let rgba = color_rgba(&color);
                    ui.horizontal(|ui| {
                        ui.add_space(12.0);
                        let (rect, _) =
                            ui.allocate_exact_size(egui::vec2(9.0, 9.0), egui::Sense::hover());
                        ui.painter().rect_filled(
                            rect,
                            0.0,
                            Color32::from_rgba_unmultiplied(
                                (rgba[0] * 255.0) as u8,
                                (rgba[1] * 255.0) as u8,
                                (rgba[2] * 255.0) as u8,
                                (rgba[3] * 255.0) as u8,
                            ),
                        );
                        if ui
                            .selectable_label(
                                is_highlighted(&self.model.highlighted_ids, &ids),
                                self.color_name_from_hex(&color),
                            )
                            .clicked()
                        {
                            self.dispatch(json!({
                                "type": "SET_HIGHLIGHT",
                                "ids": ids,
                            }));
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(format!("×{count}"));
                        });
                    });
                }
            }
        }
        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(self.text("Total Parts", "零件总数"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(self.parts.total.to_string());
                });
            });
        });
    }

    fn connector_label(&self, key: &str) -> String {
        match (self.language, key) {
            (Language::En, "conn.1end") => "1-Way End Cap",
            (Language::Zh, "conn.1end") => "1 通端帽",
            (Language::En, "conn.2straight") => "2-Way Straight",
            (Language::Zh, "conn.2straight") => "2 通直通",
            (Language::En, "conn.2L") => "2-Way L-Bend",
            (Language::Zh, "conn.2L") => "2 通弯头",
            (Language::En, "conn.3T") => "3-Way T-Joint",
            (Language::Zh, "conn.3T") => "3 通 T 型",
            (Language::En, "conn.3corner") => "3-Way Corner",
            (Language::Zh, "conn.3corner") => "3 通角",
            (Language::En, "conn.4cross") => "4-Way Cross",
            (Language::Zh, "conn.4cross") => "4 通十字",
            (Language::En, "conn.4Tcross") => "4-Way T-Cross",
            (Language::Zh, "conn.4Tcross") => "4 通 T 型",
            (Language::En, "conn.4corner") => "4-Way Corner",
            (Language::Zh, "conn.4corner") => "4 通角",
            (Language::En, "conn.5way") => "5-Way Joint",
            (Language::Zh, "conn.5way") => "5 通",
            (Language::En, "conn.6way") => "6-Way Joint",
            (Language::Zh, "conn.6way") => "6 通",
            _ => key,
        }
        .to_owned()
    }

    fn color_name(&self, color: &str) -> &'static str {
        match (self.language, color) {
            (Language::En, "red") => "red",
            (Language::En, "green") => "green",
            (Language::En, "blue") => "blue",
            (Language::En, "yellow") => "yellow",
            (Language::Zh, "red") => "红",
            (Language::Zh, "green") => "绿",
            (Language::Zh, "blue") => "蓝",
            (Language::Zh, "yellow") => "黄",
            _ => "custom",
        }
    }

    fn color_name_from_hex<'a>(&self, color: &'a str) -> &'a str {
        match color.to_ascii_lowercase().as_str() {
            "#e53e3e" => self.color_name("red"),
            "#38a169" => self.color_name("green"),
            "#3182ce" => self.color_name("blue"),
            "#ecc94b" => self.color_name("yellow"),
            _ => color,
        }
    }

    fn text(&self, en: &'static str, zh: &'static str) -> &'static str {
        self.language.text(en, zh)
    }

    fn display_toast(&self, value: &str) -> String {
        match value {
            "toast.panelBoundary" => self.text(
                "Some tubes kept — they are panel boundaries. Delete the panel first.",
                "部分管子已保留——它们是面板的边界。请先删除面板。",
            ),
            "toast.attachTubeFirst" => self.text(
                "Attach the diagonal tube to the corner first, then flip.",
                "请先把斜管接到拐角上，再翻转。",
            ),
            "toast.previewReadOnly" => self.text(
                "Live preview is read-only. Edit the file with the CLI.",
                "实时预览为只读模式，请使用 CLI 修改文件。",
            ),
            "toast.badFormat" => self.text("unrecognized file format", "无法识别的文件格式"),
            other => other,
        }
        .to_owned()
    }

    fn draw_clear_confirmation(&mut self, ctx: &egui::Context) {
        if !self.confirm_clear {
            return;
        }
        let mut open = true;
        let mut confirm = false;
        let mut cancel = false;
        egui::Window::new(self.text("Clear design", "清空设计"))
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .collapsible(false)
            .resizable(false)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label(self.text(
                    "Clear all? This cannot be undone.",
                    "确定清空全部？此操作无法撤销。",
                ));
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    let cancel_button = ui.button(self.text("Cancel", "取消"));
                    crate::acceptance::record("dialog:clear-cancel", cancel_button.rect);
                    if cancel_button.clicked() {
                        cancel = true;
                    }
                    let confirm_button = ui.button(
                        egui::RichText::new(self.text("Confirm", "确认")).color(Color32::WHITE),
                    );
                    crate::acceptance::record("dialog:clear-confirm", confirm_button.rect);
                    if confirm_button.clicked() {
                        confirm = true;
                    }
                });
            });
        if confirm {
            self.dispatch(json!({ "type": "CLEAR" }));
            self.confirm_clear = false;
        } else if cancel || !open {
            self.confirm_clear = false;
        }
    }

    fn draw_toast(&mut self, ctx: &egui::Context) {
        let Some(toast) = self.model.toast.clone() else {
            self.toast_deadline = None;
            return;
        };
        let now = ctx.input(|input| input.time);
        let deadline = *self.toast_deadline.get_or_insert(now + 3.0);
        if now >= deadline {
            self.dispatch(json!({ "type": "DISMISS_TOAST" }));
            return;
        }
        let message = self.display_toast(&toast);
        egui::Area::new(egui::Id::unique("quadro-toast"))
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 16.0))
            .show(ctx, |ui| {
                egui::Frame::popup(&ctx.global_style())
                    .fill(Color32::from_rgb(153, 27, 27))
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new(message).color(Color32::WHITE));
                    });
            });
    }
}

impl eframe::App for QuadroApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        crate::acceptance::begin_frame();
        self.process_browser_events();
        let ctx = ui.ctx().clone();
        self.update_autosave(&ctx);
        let shortcuts = ctx.input(|input| {
            (
                input.key_pressed(egui::Key::Delete) || input.key_pressed(egui::Key::Backspace),
                input.key_pressed(egui::Key::Z) && input.modifiers.command,
                input.modifiers.shift,
                input.key_pressed(egui::Key::Y) && input.modifiers.command,
                input.key_pressed(egui::Key::Escape),
            )
        });
        if shortcuts.4 {
            self.confirm_clear = false;
        }
        if shortcuts.0 && !self.model.selected_ids.is_empty() {
            self.dispatch(json!({ "type": "DELETE_SELECTED" }));
        }
        if shortcuts.1 {
            self.dispatch(json!({
                "type": if shortcuts.2 { "REDO" } else { "UNDO" },
            }));
        } else if shortcuts.3 {
            self.dispatch(json!({ "type": "REDO" }));
        }
        let narrow = ctx.content_rect().width() < 768.0;
        if narrow {
            let parts_height = if self.parts_collapsed { 60.0 } else { 240.0 };
            egui::Panel::bottom("quadro-parts")
                .exact_size(parts_height)
                .frame(panel_frame())
                .show(ui, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| self.draw_parts(ui));
                });
            egui::Panel::bottom("quadro-toolbar")
                .exact_size(354.0)
                .frame(panel_frame())
                .show(ui, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| self.draw_toolbar(ui));
                });
        } else {
            egui::Panel::left("quadro-toolbar")
                .exact_size(224.0)
                .resizable(false)
                .frame(panel_frame())
                .show(ui, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| self.draw_toolbar(ui));
                });
            egui::Panel::right("quadro-parts")
                .exact_size(224.0)
                .resizable(false)
                .frame(panel_frame())
                .show(ui, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| self.draw_parts(ui));
                });
        }

        let viewport_panel = egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(Color32::from_rgb(232, 232, 236)))
            .show(ui, |ui| {
                self.viewport.show(
                    ui,
                    ViewportInput {
                        design: &self.model.design,
                        selected: &self.model.selected_ids,
                        highlighted: &self.model.highlighted_ids,
                        selected_id: self.model.selected_id.as_deref(),
                        diagonal: self.model.diagonal,
                        touch_device: self.touch_device,
                        language_zh: self.language == Language::Zh,
                        panel_first: self.model.panel_first_tube.as_deref(),
                        slide_first: self.model.slide_first_tube.as_deref(),
                        bridge_first: self.model.bridge_first_tube.as_deref(),
                    },
                )
            });
        crate::acceptance::record("viewport", viewport_panel.response.rect);
        let viewport_action = viewport_panel.inner;
        if let Some(action) = viewport_action {
            self.handle_viewport_action(action);
        }
        self.draw_clear_confirmation(&ctx);
        self.draw_toast(&ctx);
        self.publish_test_state();
    }
}

fn engine_initial_state() -> Value {
    quadro_engine::initial_state().unwrap_or_else(|_| json!({}))
}

fn load_cached_state() -> Option<Value> {
    let window = web_sys::window()?;
    let storage = window.local_storage().ok()??;
    let text = storage.get_item(STORAGE_KEY).ok()??;
    let cached: Value = serde_json::from_str(&text).ok()?;
    let mut state = engine_initial_state();
    for key in ["design", "selectedColor", "selectedLength"] {
        if let Some(value) = cached.get(key)
            && let Some(object) = state.as_object_mut()
        {
            object.insert(key.to_owned(), value.clone());
        }
    }
    Some(state)
}

fn save_cache(state: &Value) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Ok(Some(storage)) = window.local_storage() else {
        return;
    };
    let cached = json!({
        "design": state.get("design").cloned().unwrap_or(Value::Null),
        "selectedColor": state.get("selectedColor").cloned().unwrap_or(Value::Null),
        "selectedLength": state.get("selectedLength").cloned().unwrap_or(Value::Null),
    });
    if let Ok(text) = serde_json::to_string(&cached) {
        let _ = storage.set_item(STORAGE_KEY, &text);
    }
}

fn load_language() -> Language {
    let stored = web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(LANGUAGE_KEY).ok().flatten());
    match stored.as_deref() {
        Some("en") => return Language::En,
        Some("zh") => return Language::Zh,
        _ => {}
    }
    let language = web_sys::window()
        .and_then(|window| window.navigator().language())
        .unwrap_or_else(|| "zh".to_owned());
    if language.to_ascii_lowercase().starts_with("zh") {
        Language::Zh
    } else {
        Language::En
    }
}

fn save_language(language: Language) {
    let Some(storage) = web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    else {
        return;
    };
    let _ = storage.set_item(
        LANGUAGE_KEY,
        match language {
            Language::En => "en",
            Language::Zh => "zh",
        },
    );
}

fn is_preview_view_action(action: &Value) -> bool {
    matches!(
        action.get("type").and_then(Value::as_str),
        Some(
            "LOAD_PREVIEW"
                | "SELECT"
                | "SELECT_MANY"
                | "SET_HIGHLIGHT"
                | "SET_TOAST"
                | "DISMISS_TOAST"
        )
    )
}

fn point_key(point: [f64; 3]) -> String {
    format!(
        "{},{},{}",
        point[0].round() as i64,
        point[1].round() as i64,
        point[2].round() as i64
    )
}

fn color_from_name(color: &str) -> Color32 {
    COLORS
        .iter()
        .find(|(name, _, _)| *name == color)
        .map_or(Color32::GRAY, |(_, _, color)| *color)
}

fn a11y_heading(nodes: &mut Vec<Value>, level: u8, label: &str) {
    nodes.push(json!({ "role": "heading", "level": level, "label": label }));
}

fn a11y_link(nodes: &mut Vec<Value>, label: &str, href: &str) {
    nodes.push(json!({ "role": "link", "label": label, "href": href }));
}

fn a11y_button(nodes: &mut Vec<Value>, label: impl Into<String>, action: Value, disabled: bool) {
    nodes.push(json!({
        "role": "button",
        "label": label.into(),
        "action": action,
        "disabled": disabled,
    }));
}

fn a11y_command(nodes: &mut Vec<Value>, label: &str, command: &str, disabled: bool) {
    nodes.push(json!({
        "role": "button",
        "label": label,
        "command": { "type": command },
        "disabled": disabled,
    }));
}

fn a11y_checkbox(nodes: &mut Vec<Value>, label: &str, checked: bool, action: Value) {
    nodes.push(json!({
        "role": "checkbox",
        "label": label,
        "checked": checked,
        "action": action,
    }));
}

fn a11y_row(nodes: &mut Vec<Value>, label: impl Into<String>, action: Value) {
    nodes.push(json!({
        "role": "row",
        "label": label.into(),
        "action": action,
    }));
}

fn github_button(ui: &mut egui::Ui, tooltip: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::click());
    let response = response.on_hover_text(tooltip);
    if response.clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(
            "https://github.com/vokako/quadro-3d-designer",
        ));
    }
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let background = Color32::from_rgb(55, 65, 81);
        let white = Color32::from_rgb(229, 231, 235);
        painter.rect_filled(rect, 3.0, background);
        let center = rect.center();
        let head = center + egui::vec2(0.0, -2.0);
        painter.circle_filled(head, 5.8, white);
        painter.add(egui::Shape::convex_polygon(
            vec![
                head + egui::vec2(-5.0, -2.2),
                head + egui::vec2(-6.2, -7.0),
                head + egui::vec2(-1.2, -4.6),
            ],
            white,
            Stroke::NONE,
        ));
        painter.add(egui::Shape::convex_polygon(
            vec![
                head + egui::vec2(5.0, -2.2),
                head + egui::vec2(6.2, -7.0),
                head + egui::vec2(1.2, -4.6),
            ],
            white,
            Stroke::NONE,
        ));
        painter.circle_filled(center + egui::vec2(0.0, 5.0), 6.0, white);
        painter.circle_filled(center + egui::vec2(0.0, 8.4), 2.7, background);
        painter.line_segment(
            [center + egui::vec2(4.6, 6.4), center + egui::vec2(7.2, 4.6)],
            Stroke::new(1.7, white),
        );
    }
    response
}

fn random_color_button(ui: &mut egui::Ui, selected: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let center = rect.center();
        let radius = rect.width() * 0.48;
        let palette = [
            Color32::from_rgb(229, 62, 62),
            Color32::from_rgb(237, 137, 54),
            Color32::from_rgb(236, 201, 75),
            Color32::from_rgb(56, 161, 105),
            Color32::from_rgb(49, 130, 206),
            Color32::from_rgb(128, 90, 213),
            Color32::from_rgb(229, 62, 62),
        ];
        for index in 0..12 {
            let start = index as f32 / 12.0 * std::f32::consts::TAU;
            let end = (index + 1) as f32 / 12.0 * std::f32::consts::TAU;
            let point =
                |angle: f32| center + egui::vec2(angle.cos() * radius, angle.sin() * radius);
            painter.add(egui::Shape::convex_polygon(
                vec![center, point(start), point(end)],
                palette[index * 6 / 12],
                Stroke::NONE,
            ));
        }
        painter.rect_stroke(
            rect,
            4.0,
            Stroke::new(
                if selected { 2.0 } else { 1.0 },
                if selected {
                    Color32::WHITE
                } else {
                    Color32::from_gray(60)
                },
            ),
            egui::StrokeKind::Inside,
        );
    }
    response
}

fn is_highlighted(current: &[String], ids: &[String]) -> bool {
    let mut current = current.to_vec();
    let mut ids = ids.to_vec();
    current.sort();
    ids.sort();
    !ids.is_empty() && current == ids
}

fn part_row(ui: &mut egui::Ui, label: &str, count: usize, highlighted: bool) -> egui::Response {
    ui.add_sized(
        [ui.available_width(), 24.0],
        egui::Button::new(egui::RichText::new(format!("{label}   ×{count}")).color(
            if highlighted {
                Color32::from_rgb(252, 211, 77)
            } else {
                Color32::from_gray(210)
            },
        ))
        .fill(Color32::TRANSPARENT),
    )
}

fn connector_part_row(
    ui: &mut egui::Ui,
    label: &str,
    count: usize,
    highlighted: bool,
    directions: &[[i32; 3]],
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 24.0), egui::Sense::click());
    if highlighted || response.hovered() {
        ui.painter().rect_filled(
            rect,
            3.0,
            if highlighted {
                Color32::from_rgba_unmultiplied(245, 158, 11, 38)
            } else {
                Color32::from_rgb(31, 41, 55)
            },
        );
    }
    let painter = ui.painter();
    let center = egui::pos2(rect.left() + 18.0, rect.center().y);
    let length = 5.0;
    for direction in directions {
        let x = (direction[0] - direction[2]) as f32 * 0.866 * length;
        let y = ((direction[0] + direction[2]) as f32 * 0.5 - direction[1] as f32) * length;
        painter.line_segment(
            [center, center + egui::vec2(x, y)],
            Stroke::new(2.0, Color32::from_rgb(156, 163, 175)),
        );
    }
    painter.circle_filled(center, 3.2, Color32::from_rgb(107, 114, 128));
    let color = if highlighted {
        Color32::from_rgb(252, 211, 77)
    } else {
        Color32::from_gray(209)
    };
    painter.text(
        egui::pos2(rect.left() + 38.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(11.0),
        color,
    );
    painter.text(
        egui::pos2(rect.right() - 2.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        format!("×{count}"),
        egui::FontId::proportional(10.0),
        Color32::from_gray(115),
    );
    response
}

fn section(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(10.0);
    ui.label(
        egui::RichText::new(title.to_uppercase())
            .color(Color32::from_rgb(107, 114, 128))
            .size(11.0)
            .strong(),
    );
    add(ui);
}

fn panel_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(BG)
        .inner_margin(egui::Margin::symmetric(16, 14))
}

fn file_button(ui: &mut egui::Ui, label: &str, fill: Color32) -> egui::Response {
    ui.add_sized(
        [ui.available_width(), 30.0],
        egui::Button::new(egui::RichText::new(label).color(Color32::WHITE)).fill(fill),
    )
}

fn observed_file_button(ui: &mut egui::Ui, key: &str, label: &str, fill: Color32) -> bool {
    let response = file_button(ui, label, fill);
    crate::acceptance::record(key, response.rect);
    response.clicked()
}

fn configure_style(ctx: &egui::Context) {
    let mut style = (*ctx.global_style()).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.panel_fill = BG;
    style.visuals.window_fill = PANEL;
    style.visuals.extreme_bg_color = Color32::from_gray(12);
    style.visuals.selection.bg_fill = ACCENT;
    style.visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(10.0, 7.0);
    style.spacing.scroll.bar_width = 6.0;
    ctx.set_global_style(style);
}

fn install_cjk_font(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let cjk = "Quadro CJK".to_owned();
    fonts.font_data.insert(
        cjk.clone(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/NotoSansCJKsc-Editor.otf"
        ))),
    );
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, cjk.clone());
    ctx.set_fonts(fonts);
}
