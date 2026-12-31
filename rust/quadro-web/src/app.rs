use crate::browser_io::{BrowserBridge, BrowserEvent, FilePayload};
use crate::model::{DesignView, StateView, color_rgba};
use crate::parts::{PartsSummary, summarize};
use crate::viewport::{Viewport, ViewportAction, ViewportInput};
use eframe::egui::{self, Color32, Stroke};
use serde::Serialize;
use serde_json::{Value, json};

const STORAGE_KEY: &str = "quadro-autosave";
const LANGUAGE_KEY: &str = "quadro-lang";
const BG: Color32 = Color32::from_rgb(16, 24, 40);
const PANEL: Color32 = Color32::from_rgb(16, 24, 40);
const GRAY_800: Color32 = Color32::from_rgb(30, 41, 57);
const GRAY_700: Color32 = Color32::from_rgb(55, 65, 81);
const TEXT: Color32 = Color32::from_rgb(209, 213, 220);
const MUTED: Color32 = Color32::from_rgb(153, 161, 175);
const LABEL: Color32 = Color32::from_rgb(106, 114, 130);
const ACCENT: Color32 = Color32::from_rgb(21, 93, 252);
const NEW_FILE: Color32 = Color32::from_rgb(25, 60, 184);
const RED_CLEAR_BG: Color32 = Color32::from_rgb(130, 24, 26);
const RED_CLEAR_TEXT: Color32 = Color32::from_rgb(255, 162, 162);
pub(crate) const FONT_SEMIBOLD: &str = "Quadro Semibold";
pub(crate) const FONT_BOLD: &str = "Quadro Bold";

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

#[derive(Serialize)]
struct HistorySnapshot {
    past: usize,
    future: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TestStateSnapshot<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    design: Option<&'a DesignView>,
    selected_id: Option<&'a str>,
    selected_ids: &'a [String],
    highlighted_ids: &'a [String],
    selected_color: &'a str,
    selected_length: f64,
    diagonal: bool,
    curved: bool,
    panel_first_tube: Option<&'a str>,
    slide_first_tube: Option<&'a str>,
    bridge_first_tube: Option<&'a str>,
    toast: Option<&'a str>,
    history: HistorySnapshot,
    language: &'static str,
    preview: bool,
    pixels_per_point: f32,
    touch_selection_mode: bool,
    parts_collapsed: bool,
    hovered_id: Option<&'a str>,
    controls: &'a Value,
}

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
    random_color_texture: egui::TextureHandle,
    github_texture: egui::TextureHandle,
    pixels_per_point: f32,
    published_state_revision: Option<u64>,
    published_frame_state: String,
    published_a11y_key: String,
}

impl QuadroApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        if let Some(render_state) = &cc.wgpu_render_state {
            crate::viewport::init(render_state);
        }
        configure_style(&cc.egui_ctx);
        install_cjk_font(&cc.egui_ctx);
        crate::web_glyphs::install(&cc.egui_ctx);
        let preview = web_sys::window()
            .and_then(|window| window.location().search().ok())
            .is_some_and(|search| search.contains("preview=1"));
        let mut state = if preview {
            engine_initial_state()
        } else {
            load_cached_state().unwrap_or_else(engine_initial_state)
        };
        let mut id_seed = js_sys::Date::now();
        let ids_normalized = state
            .get_mut("design")
            .is_some_and(|design| crate::model::normalize_design_ids(design, &mut id_seed));
        let model = StateView::from_json(&state).unwrap_or_default();
        let parts = summarize(&model.design);
        let language = load_language();
        let parts_collapsed = web_sys::window()
            .and_then(|window| window.inner_width().ok())
            .and_then(|width| width.as_f64())
            .is_some_and(|width| width < 768.0);
        let random_color_texture = cc.egui_ctx.load_texture(
            "quadro-random-color",
            random_color_image(),
            egui::TextureOptions::LINEAR,
        );
        let github_texture = cc.egui_ctx.load_texture(
            "quadro-github-mark",
            egui::ColorImage::from_rgba_unmultiplied(
                [16, 16],
                include_bytes!("../assets/github-mark.rgba"),
            ),
            egui::TextureOptions::NEAREST,
        );
        let mut app = Self {
            viewport: Viewport::default(),
            state,
            model,
            parts,
            revision: 0,
            id_seed,
            language,
            browser: BrowserBridge::new(cc.egui_ctx.clone()),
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
            random_color_texture,
            github_texture,
            pixels_per_point: cc.egui_ctx.pixels_per_point(),
            published_state_revision: None,
            published_frame_state: String::new(),
            published_a11y_key: String::new(),
        };
        if ids_normalized && !preview {
            save_cache(&app.state);
        }
        app.revision = 1;
        app.viewport.set_scene(app.revision);
        app.publish_test_state();
        app
    }

    fn dispatch(&mut self, action: Value) {
        if self.preview && !is_preview_view_action(&action) {
            self.toast("toast.previewReadOnly");
            return;
        }
        match quadro_engine::reduce_design_state_json_ref(&self.state, &action, self.id_seed) {
            Ok((next, design_changed)) => {
                self.id_seed += 1000.0;
                self.state = next;
                self.sync_model();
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
            self.viewport.set_scene(self.revision);
            self.publish_test_state();
        }
    }

    fn publish_test_state(&mut self) {
        let controls = crate::acceptance::snapshot();
        let revision_changed = self.published_state_revision != Some(self.revision);
        let frame = TestStateSnapshot {
            design: None,
            selected_id: self.model.selected_id.as_deref(),
            selected_ids: &self.model.selected_ids,
            highlighted_ids: &self.model.highlighted_ids,
            selected_color: &self.model.selected_color,
            selected_length: self.model.selected_length,
            diagonal: self.model.diagonal,
            curved: self.model.curved,
            panel_first_tube: self.model.panel_first_tube.as_deref(),
            slide_first_tube: self.model.slide_first_tube.as_deref(),
            bridge_first_tube: self.model.bridge_first_tube.as_deref(),
            toast: self.model.toast.as_deref(),
            history: HistorySnapshot {
                past: self.model.past.len(),
                future: self.model.future.len(),
            },
            language: match self.language {
                Language::En => "en",
                Language::Zh => "zh",
            },
            preview: self.preview,
            pixels_per_point: self.pixels_per_point,
            touch_selection_mode: self.viewport.touch_selection_mode(),
            parts_collapsed: self.parts_collapsed,
            hovered_id: self.viewport.hovered_id(),
            controls: &controls,
        };
        if let Ok(frame_text) = serde_json::to_string(&frame) {
            if revision_changed {
                let full = TestStateSnapshot {
                    design: Some(&self.model.design),
                    ..frame
                };
                if let Ok(text) = serde_json::to_string(&full) {
                    self.browser.publish_state(&text);
                    self.published_state_revision = Some(self.revision);
                }
            } else if frame_text != self.published_frame_state {
                self.browser.patch_state(&frame_text);
            }
            self.published_frame_state = frame_text;
        }

        let a11y_key = format!(
            "{}|{:?}|{:?}|{}|{}|{}|{}|{}|{}",
            self.revision,
            self.language,
            self.linked_file,
            self.confirm_clear,
            self.preview,
            self.filesystem_supported,
            self.touch_device,
            self.viewport.touch_selection_mode(),
            self.parts_collapsed,
        );
        if a11y_key != self.published_a11y_key {
            self.published_a11y_key = a11y_key;
            self.publish_a11y();
        }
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
            Ok(mut design) if design.is_object() => {
                let mut id_seed = self.id_seed.max(js_sys::Date::now());
                crate::model::normalize_design_ids(&mut design, &mut id_seed);
                self.id_seed = id_seed;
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
        let narrow = ui.ctx().content_rect().width() < 768.0;
        let content_width = (ui.available_width() - if narrow { 15.0 } else { 0.0 }).max(0.0);
        ui.set_width(content_width);
        let header = ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let title = tracked_galley(
                    ui.painter(),
                    "QUADRO",
                    egui::FontId::new(16.0, bold_family()),
                    Color32::WHITE,
                    0.5,
                );
                let (title_slot, _) =
                    ui.allocate_exact_size(egui::vec2(96.0, 20.0), egui::Sense::hover());
                ui.painter().galley(
                    title_slot.left_top() - egui::vec2(0.0, 1.0),
                    title,
                    Color32::WHITE,
                );
                let subtitle = tracked_galley(
                    ui.painter(),
                    self.text("Designer", "攀爬架设计器"),
                    egui::FontId::new(16.0, semibold_family()),
                    TEXT,
                    0.0,
                );
                let (subtitle_slot, _) =
                    ui.allocate_exact_size(egui::vec2(96.0, 20.0), egui::Sense::hover());
                ui.painter().galley(
                    subtitle_slot.left_top() - egui::vec2(2.0, 0.0),
                    subtitle,
                    TEXT,
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let language_button = language_button(ui, self.text("中文", "EN"));
                crate::acceptance::record("layout:language", language_button.rect);
                if language_button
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
                let github = github_button(
                    ui,
                    self.text("View source on GitHub", "在 GitHub 查看源码"),
                    self.github_texture.id(),
                );
                crate::acceptance::record("layout:github", github.rect);
            });
        });
        crate::acceptance::record("layout:header", header.response.rect);
        ui.add_space(12.0);
        let paragraph_text = self.text(
                "Left-drag: box select · Right-drag: rotate · Middle-drag: pan · Wheel: zoom · Alt: free move",
                "左键拖动框选 · 右键旋转 · 中键平移 · 滚轮缩放 · Alt 自由移动",
            );
        let paragraph = ui.label(
            egui::RichText::new(paragraph_text)
                .color(Color32::TRANSPARENT)
                .size(10.0)
                .extra_letter_spacing(0.12)
                .line_height(Some(16.25)),
        );
        let mut job = egui::text::LayoutJob::default();
        job.wrap.max_width = content_width;
        let mut format = egui::TextFormat::simple(egui::FontId::proportional(10.0), LABEL);
        format.extra_letter_spacing = 0.12;
        format.line_height = Some(16.25);
        job.append(paragraph_text, 0.0, format);
        let paragraph_galley = ui.painter().layout_job(job);
        ui.painter().galley(
            paragraph.rect.left_top() - egui::vec2(0.0, 1.0),
            paragraph_galley,
            LABEL,
        );
        crate::acceptance::record("layout:camera-controls", paragraph.rect);
        ui.add_space(12.5);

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
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let button_width = (content_width - 4.0) / 2.0;
            let undo = flat_button(
                ui,
                &format!("↶ {}", self.text("Undo", "撤销")),
                button_width,
                28.0,
                GRAY_800,
                TEXT,
                FlatButtonOptions {
                    enabled: can_undo,
                    ..CENTER_BUTTON
                },
            );
            crate::acceptance::record("undo", undo.rect);
            if undo.clicked() {
                self.dispatch(json!({ "type": "UNDO" }));
            }
            let redo = flat_button(
                ui,
                &format!("↷ {}", self.text("Redo", "重做")),
                button_width,
                28.0,
                GRAY_800,
                TEXT,
                FlatButtonOptions {
                    enabled: can_redo,
                    ..CENTER_BUTTON
                },
            );
            crate::acceptance::record("redo", redo.rect);
            if redo.clicked() {
                self.dispatch(json!({ "type": "REDO" }));
            }
        });

        section(ui, self.text("Color", "颜色"), |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let color_width = ((content_width - 32.0) / 5.0).min(32.0);
                for (name, _, color) in COLORS {
                    let selected = self.model.selected_color == name;
                    let response = color_chip_button(ui, color, selected, color_width);
                    crate::acceptance::record(&format!("color:{name}"), response.rect);
                    if response.clicked() {
                        self.dispatch(json!({ "type": "SET_COLOR", "color": name }));
                    }
                }
                let selected = self.model.selected_color == "random";
                let response =
                    random_color_button(ui, selected, color_width, self.random_color_texture.id());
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
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let button_width = (content_width - 8.0) / 3.0;
                for length in LENGTHS {
                    let selected = self.model.selected_length == f64::from(length);
                    let response = flat_button(
                        ui,
                        &format!("{length}cm"),
                        button_width,
                        28.0,
                        if selected { ACCENT } else { GRAY_800 },
                        if selected { Color32::WHITE } else { TEXT },
                        CENTER_BUTTON,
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
                    let diagonal = ui.add_sized(
                        [ui.available_width(), 28.0],
                        egui::Button::new(label).fill(if self.model.diagonal {
                            ACCENT
                        } else {
                            Color32::from_rgb(55, 65, 81)
                        }),
                    );
                    crate::acceptance::record("connector:diagonal", diagonal.rect);
                    if diagonal.clicked() {
                        self.dispatch(json!({ "type": "TOGGLE_DIAGONAL" }));
                    }
                }
                let mut curved = self.model.curved;
                let curved_response = ui.checkbox(
                    &mut curved,
                    self.text("Curved (Half-circle)", "弯管（半圆）"),
                );
                crate::acceptance::record("connector:curved", curved_response.rect);
                if curved_response.changed() {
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
                    let delete = ui.add_sized(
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
                    );
                    crate::acceptance::record("selection:delete", delete.rect);
                    if delete.clicked() {
                        self.dispatch(json!({ "type": "DELETE_SELECTED" }));
                    }
                },
            );
        }

        self.draw_selected_object(ui);

        let remaining = ui.available_height() - 246.0;
        if remaining > 0.0 {
            ui.add_space(remaining);
        }

        if !self.preview {
            self.draw_autosave(ui);
        }

        section_with_gap(ui, 4.0, self.text("File", "文件"), |ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                if observed_file_button(
                    ui,
                    "file:import",
                    self.text("Import", "导入"),
                    GRAY_800,
                    TEXT,
                ) {
                    self.browser.pick_file();
                }
                if observed_file_button(
                    ui,
                    "file:export-qdf",
                    self.text("Export QDF", "导出 QDF"),
                    GRAY_800,
                    TEXT,
                ) {
                    self.export_qdf();
                }
                if observed_file_button(
                    ui,
                    "file:export-json",
                    self.text("Export JSON", "导出 JSON"),
                    GRAY_800,
                    TEXT,
                ) {
                    self.export_json();
                }
                if observed_file_button(
                    ui,
                    "file:clear",
                    self.text("Clear All", "清空全部"),
                    RED_CLEAR_BG,
                    RED_CLEAR_TEXT,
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
                    ui.spacing_mut().item_spacing.y = 4.0;
                    if observed_file_button(
                        ui,
                        "file:new",
                        self.text("New file…", "新建文件…"),
                        NEW_FILE,
                        Color32::WHITE,
                    ) && let Ok(text) = self.design_json_text()
                    {
                        self.autosave_status = AutoSaveStatus::Saving;
                        self.browser.link_save_file(&text);
                    }
                    if observed_file_button(
                        ui,
                        "file:open",
                        self.text("Open file…", "打开文件…"),
                        GRAY_800,
                        TEXT,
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
                self.draw_color_edit(ui, "tube:color", true, Some(&tube.color), |color, this| {
                    this.dispatch(json!({
                        "type": "EDIT_TUBE_COLOR",
                        "tubeId": selected_id,
                        "color": color,
                    }));
                });
                if tube.curved.unwrap_or(false) {
                    ui.columns(2, |columns| {
                        let rotate_left = columns[0].button(self.text("↺ Left 90°", "↺ 左转 90°"));
                        crate::acceptance::record("tube:rotate-left", rotate_left.rect);
                        if rotate_left.clicked() {
                            self.dispatch(json!({
                                "type": "ROTATE_CURVE",
                                "tubeId": selected_id,
                                "direction": -1,
                            }));
                        }
                        let rotate_right =
                            columns[1].button(self.text("↻ Right 90°", "↻ 右转 90°"));
                        crate::acceptance::record("tube:rotate-right", rotate_right.rect);
                        if rotate_right.clicked() {
                            self.dispatch(json!({
                                "type": "ROTATE_CURVE",
                                "tubeId": selected_id,
                                "direction": 1,
                            }));
                        }
                    });
                }
                let add_panel = ui.add_sized(
                    [ui.available_width(), 28.0],
                    egui::Button::new(if self.model.panel_first_tube.is_some() {
                        self.text("Select 2nd Tube", "选择第二根管子")
                    } else {
                        self.text("Add Panel", "添加面板")
                    })
                    .fill(Color32::from_rgb(146, 64, 14)),
                );
                crate::acceptance::record("tube:add-panel", add_panel.rect);
                if add_panel.clicked() {
                    self.dispatch(json!({ "type": "ADD_PANEL", "tubeId": selected_id }));
                }
                let add_slide = ui.add_sized(
                    [ui.available_width(), 28.0],
                    egui::Button::new(if self.model.slide_first_tube.is_some() {
                        self.text("Select Vertical Tube", "选择竖直管子")
                    } else {
                        self.text("Add Slide", "添加滑梯")
                    })
                    .fill(Color32::from_rgb(15, 118, 110)),
                );
                crate::acceptance::record("tube:add-slide", add_slide.rect);
                if add_slide.clicked() {
                    self.dispatch(json!({ "type": "ADD_SLIDE", "tubeId": selected_id }));
                }
                let add_bridge = ui.add_sized(
                    [ui.available_width(), 28.0],
                    egui::Button::new(if self.model.bridge_first_tube.is_some() {
                        self.text("Select Parallel Tube", "选择平行管子")
                    } else {
                        self.text("Add Bridge", "添加吊桥")
                    })
                    .fill(Color32::from_rgb(120, 53, 15)),
                );
                crate::acceptance::record("tube:add-bridge", add_bridge.rect);
                if add_bridge.clicked() {
                    self.dispatch(json!({ "type": "ADD_BRIDGE", "tubeId": selected_id }));
                }
                let delete_tube = ui.add_sized(
                    [ui.available_width(), 30.0],
                    egui::Button::new(self.text("Delete Tube", "删除管子"))
                        .fill(Color32::from_rgb(185, 28, 28)),
                );
                crate::acceptance::record("tube:delete", delete_tube.rect);
                if delete_tube.clicked() {
                    self.dispatch(json!({ "type": "DELETE_SELECTED" }));
                }
            });
        } else if self.selected_corner().is_some() {
            section(ui, self.text("Edit Corner", "编辑拐角"), |ui| {
                let flip = ui.button(self.text("Flip Direction", "翻转方向"));
                crate::acceptance::record("corner:flip", flip.rect);
                if flip.clicked() {
                    self.dispatch(json!({
                        "type": "FLIP_CORNER",
                        "cornerId": selected_id,
                    }));
                }
                let delete = ui.add_sized(
                    [ui.available_width(), 30.0],
                    egui::Button::new(self.text("Delete Corner", "删除拐角"))
                        .fill(Color32::from_rgb(185, 28, 28)),
                );
                crate::acceptance::record("corner:delete", delete.rect);
                if delete.clicked() {
                    self.dispatch(json!({ "type": "DELETE_SELECTED" }));
                }
            });
        } else if let Some(slide) = self.selected_slide().cloned() {
            section(ui, self.text("Edit Slide", "编辑滑梯"), |ui| {
                self.draw_color_edit(
                    ui,
                    "slide:color",
                    false,
                    Some(&slide.color),
                    |color, this| {
                        this.dispatch(json!({
                            "type": "EDIT_SLIDE_COLOR",
                            "slideId": selected_id,
                            "color": color,
                        }));
                    },
                );
                let flip = ui.button(self.text("Flip Direction", "翻转方向"));
                crate::acceptance::record("slide:flip", flip.rect);
                if flip.clicked() {
                    self.dispatch(json!({ "type": "FLIP_SLIDE", "slideId": selected_id }));
                }
                let delete = ui.add_sized(
                    [ui.available_width(), 30.0],
                    egui::Button::new(self.text("Delete Slide", "删除滑梯"))
                        .fill(Color32::from_rgb(185, 28, 28)),
                );
                crate::acceptance::record("slide:delete", delete.rect);
                if delete.clicked() {
                    self.dispatch(json!({ "type": "DELETE_SELECTED" }));
                }
            });
        } else if let Some(bridge) = self.selected_bridge().cloned() {
            section(ui, self.text("Edit Bridge", "编辑吊桥"), |ui| {
                self.draw_color_edit(
                    ui,
                    "bridge:color",
                    false,
                    Some(&bridge.color),
                    |color, this| {
                        this.dispatch(json!({
                            "type": "EDIT_BRIDGE_COLOR",
                            "bridgeId": selected_id,
                            "color": color,
                        }));
                    },
                );
                let delete = ui.add_sized(
                    [ui.available_width(), 30.0],
                    egui::Button::new(self.text("Delete Bridge", "删除吊桥"))
                        .fill(Color32::from_rgb(185, 28, 28)),
                );
                crate::acceptance::record("bridge:delete", delete.rect);
                if delete.clicked() {
                    self.dispatch(json!({ "type": "DELETE_SELECTED" }));
                }
            });
        } else if let Some(panel) = self.selected_panel().cloned() {
            section(ui, self.text("Edit Panel", "编辑面板"), |ui| {
                self.draw_color_edit(
                    ui,
                    "panel:color",
                    false,
                    Some(&panel.color),
                    |color, this| {
                        this.dispatch(json!({
                            "type": "EDIT_PANEL_COLOR",
                            "panelId": selected_id,
                            "color": color,
                        }));
                    },
                );
                ui.columns(3, |columns| {
                    for (index, (key, en, zh)) in MATERIALS.into_iter().enumerate() {
                        let active = panel.material.as_deref().unwrap_or("solid") == key;
                        let material =
                            columns[index % 3].selectable_label(active, self.text(en, zh));
                        crate::acceptance::record(&format!("panel:material:{key}"), material.rect);
                        if material.clicked() {
                            self.dispatch(json!({
                                "type": "SET_PANEL_MATERIAL",
                                "panelId": selected_id,
                                "material": key,
                            }));
                        }
                    }
                });
                if panel.material.as_deref() == Some("rainbow") {
                    let direction = ui.button(match self.language {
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
                    });
                    crate::acceptance::record("panel:rainbow-direction", direction.rect);
                    if direction.clicked() {
                        self.dispatch(json!({
                            "type": "TOGGLE_RAINBOW_DIR",
                            "panelId": selected_id,
                        }));
                    }
                }
                let flip = ui.button(self.text("Flip Side", "翻转朝向"));
                crate::acceptance::record("panel:flip", flip.rect);
                if flip.clicked() {
                    self.dispatch(json!({ "type": "FLIP_PANEL", "panelId": selected_id }));
                }
                let delete = ui.add_sized(
                    [ui.available_width(), 30.0],
                    egui::Button::new(self.text("Delete Panel", "删除面板"))
                        .fill(Color32::from_rgb(185, 28, 28)),
                );
                crate::acceptance::record("panel:delete", delete.rect);
                if delete.clicked() {
                    self.dispatch(json!({ "type": "DELETE_SELECTED" }));
                }
            });
        }
    }

    fn draw_color_edit(
        &mut self,
        ui: &mut egui::Ui,
        key_prefix: &str,
        names: bool,
        active: Option<&str>,
        mut apply: impl FnMut(&'static str, &mut Self),
    ) {
        ui.horizontal(|ui| {
            for (name, hex, color) in COLORS {
                let value = if names { name } else { hex };
                let selected = active == Some(value);
                let response = ui.add(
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
                );
                crate::acceptance::record(&format!("{key_prefix}:{name}"), response.rect);
                if response.clicked() {
                    apply(if names { name } else { hex }, self);
                }
            }
        });
    }

    fn draw_parts(&mut self, ui: &mut egui::Ui) {
        let narrow = ui.ctx().content_rect().width() < 768.0;
        ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
        let (header_rect, header) = parts_header(
            ui,
            self.text("Parts List", "零件清单"),
            self.parts_collapsed,
            if narrow { 39.0 } else { 47.0 },
            if narrow { 12.0 } else { 16.0 },
        );
        crate::acceptance::record("parts:toggle", header_rect);
        if header.clicked() {
            self.parts_collapsed = !self.parts_collapsed;
        }
        if self.parts_collapsed {
            return;
        }
        egui::Frame::NONE
            .inner_margin(egui::Margin {
                left: 16,
                right: 16,
                top: 0,
                bottom: 16,
            })
            .show(ui, |ui| self.draw_parts_body(ui));
    }

    fn draw_parts_body(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
        if !self.parts.tube_groups.is_empty() {
            parts_heading(
                ui,
                &format!(
                    "{} ({})",
                    self.text("Tubes", "管子"),
                    self.model.design.tubes.len()
                ),
            );
            for group_index in 0..self.parts.tube_groups.len() {
                let clicked_ids = {
                    let group = &self.parts.tube_groups[group_index];
                    let row = tube_group_row(
                        ui,
                        group.length,
                        group.count,
                        is_highlighted(&self.model.highlighted_ids, &group.ids),
                    );
                    crate::acceptance::record(&format!("parts:tube:{}", group.length), row.rect);
                    row.clicked().then(|| group.ids.clone())
                };
                if let Some(ids) = clicked_ids {
                    self.dispatch(json!({ "type": "SET_HIGHLIGHT", "ids": ids }));
                }
                for color_index in 0..self.parts.tube_groups[group_index].colors.len() {
                    let clicked_ids = {
                        let group = &self.parts.tube_groups[group_index];
                        let color = &group.colors[color_index];
                        let row = parts_color_row(
                            ui,
                            color_from_name(&color.color),
                            self.color_name(&color.color),
                            color.count,
                            is_highlighted(&self.model.highlighted_ids, &color.ids),
                            false,
                        );
                        crate::acceptance::record(
                            &format!("parts:tube-color:{}:{}", group.length, color.color),
                            row.rect,
                        );
                        row.clicked().then(|| color.ids.clone())
                    };
                    if let Some(ids) = clicked_ids {
                        self.dispatch(json!({ "type": "SET_HIGHLIGHT", "ids": ids }));
                    }
                }
            }
            ui.add_space(16.0);
        }
        if !self.parts.connector_groups.is_empty() || !self.parts.corner_ids.is_empty() {
            parts_heading(
                ui,
                &format!(
                    "{} ({})",
                    self.text("Connectors", "连接件"),
                    self.model.design.connectors.len() + self.model.design.corners.len()
                ),
            );
            for group_index in 0..self.parts.connector_groups.len() {
                let clicked_ids = {
                    let group = &self.parts.connector_groups[group_index];
                    let row = connector_part_row(
                        ui,
                        &self.connector_label(&group.key),
                        group.count,
                        is_highlighted(&self.model.highlighted_ids, &group.ids),
                        &group.directions,
                    );
                    crate::acceptance::record(&format!("parts:connector:{}", group.key), row.rect);
                    row.clicked().then(|| group.ids.clone())
                };
                if let Some(ids) = clicked_ids {
                    self.dispatch(json!({ "type": "SET_HIGHLIGHT", "ids": ids }));
                }
            }
            if !self.parts.corner_ids.is_empty() {
                let clicked_ids = {
                    let row = corner_part_row(
                        ui,
                        self.text("45° Corner", "45° 拐角"),
                        self.parts.corner_ids.len(),
                        is_highlighted(&self.model.highlighted_ids, &self.parts.corner_ids),
                    );
                    crate::acceptance::record("parts:corner", row.rect);
                    row.clicked().then(|| self.parts.corner_ids.clone())
                };
                if let Some(ids) = clicked_ids {
                    self.dispatch(json!({ "type": "SET_HIGHLIGHT", "ids": ids }));
                }
            }
            ui.add_space(16.0);
        }
        if !self.parts.panel_groups.is_empty() {
            parts_heading(
                ui,
                &format!(
                    "{} ({})",
                    self.text("Panels", "面板"),
                    self.model.design.panels.len()
                ),
            );
            for group_index in 0..self.parts.panel_groups.len() {
                let clicked_ids = {
                    let group = &self.parts.panel_groups[group_index];
                    let row = panel_group_row(
                        ui,
                        &group.size,
                        is_highlighted(&self.model.highlighted_ids, &group.ids),
                    );
                    crate::acceptance::record(&format!("parts:panel:{}", group.size), row.rect);
                    row.clicked().then(|| group.ids.clone())
                };
                if let Some(ids) = clicked_ids {
                    self.dispatch(json!({ "type": "SET_HIGHLIGHT", "ids": ids }));
                }
                for color_index in 0..self.parts.panel_groups[group_index].colors.len() {
                    let clicked_ids = {
                        let group = &self.parts.panel_groups[group_index];
                        let (color, count, ids) = &group.colors[color_index];
                        let rgba = color_rgba(color);
                        let row = parts_color_row(
                            ui,
                            Color32::from_rgba_unmultiplied(
                                (rgba[0] * 255.0) as u8,
                                (rgba[1] * 255.0) as u8,
                                (rgba[2] * 255.0) as u8,
                                (rgba[3] * 255.0) as u8,
                            ),
                            self.color_name_from_hex(color),
                            *count,
                            is_highlighted(&self.model.highlighted_ids, ids),
                            true,
                        );
                        crate::acceptance::record(
                            &format!("parts:panel-color:{}:{color}", group.size),
                            row.rect,
                        );
                        row.clicked().then(|| ids.clone())
                    };
                    if let Some(ids) = clicked_ids {
                        self.dispatch(json!({ "type": "SET_HIGHLIGHT", "ids": ids }));
                    }
                }
            }
            ui.add_space(16.0);
        }
        let footer_y = ui.cursor().min.y;
        let body_rect = ui.max_rect();
        let border_y = footer_y.round();
        ui.painter().rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(body_rect.left(), border_y),
                egui::pos2(body_rect.right(), border_y + 1.0),
            ),
            0.0,
            GRAY_800,
        );
        ui.add_space(13.0);
        let (row, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 16.0), egui::Sense::hover());
        ui.painter().text(
            egui::pos2(row.left(), row.center().y),
            egui::Align2::LEFT_CENTER,
            self.text("Total Parts", "零件总数"),
            egui::FontId::new(12.0, egui::FontFamily::Proportional),
            Color32::WHITE,
        );
        ui.painter().text(
            egui::pos2(row.right(), row.center().y),
            egui::Align2::RIGHT_CENTER,
            self.parts.total.to_string(),
            egui::FontId::new(12.0, egui::FontFamily::Proportional),
            Color32::WHITE,
        );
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
        self.pixels_per_point = ctx.pixels_per_point();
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
        let mut mobile_scrollbar = None;
        if narrow {
            let edge_height = ctx.content_rect().height() * 0.45;
            let parts_height = if self.parts_collapsed {
                40.0
            } else {
                edge_height + 1.0
            };
            let parts_panel = egui::Panel::bottom("quadro-parts")
                .exact_size(parts_height)
                .show_separator_line(false)
                .frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin {
                    left: 0,
                    right: 0,
                    top: 1,
                    bottom: 0,
                }))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| self.draw_parts(ui));
                });
            let parts_rect = parts_panel.response.rect;
            ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::unique("quadro-mobile-parts-border"),
            ))
            .rect_filled(
                egui::Rect::from_min_max(
                    parts_rect.left_top(),
                    egui::pos2(parts_rect.right(), parts_rect.top() + 1.0),
                ),
                0.0,
                GRAY_800,
            );
            let toolbar_panel = egui::Panel::bottom("quadro-toolbar")
                .exact_size(edge_height)
                .frame(panel_frame())
                .show(ui, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| self.draw_toolbar(ui))
                });
            let scroll = &toolbar_panel.inner;
            mobile_scrollbar = Some((
                toolbar_panel.response.rect,
                scroll.state.clamped_offset().y,
                scroll.content_size.y,
                scroll.inner_rect.height(),
            ));
        } else {
            egui::Panel::left("quadro-toolbar")
                .exact_size(224.0)
                .resizable(false)
                .show_separator_line(false)
                .frame(panel_frame().inner_margin(egui::Margin {
                    left: 16,
                    right: 17,
                    top: 16,
                    bottom: 16,
                }))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| self.draw_toolbar(ui));
                });
            egui::Panel::right("quadro-parts")
                .exact_size(224.0)
                .resizable(false)
                .frame(egui::Frame::new().fill(BG))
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
        if let Some((rect, offset, content_height, viewport_height)) = mobile_scrollbar {
            draw_mobile_scrollbar(&ctx, rect, offset, content_height, viewport_height);
        }
        if !narrow {
            let left_border_x = ctx.content_rect().left() + 223.0;
            ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::unique("quadro-toolbar-border"),
            ))
            .line_segment(
                [
                    egui::pos2(left_border_x, ctx.content_rect().top()),
                    egui::pos2(left_border_x, ctx.content_rect().bottom()),
                ],
                Stroke::new(1.0, GRAY_800),
            );
            let border_x = ctx.content_rect().right() - 224.0;
            ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::unique("quadro-parts-border"),
            ))
            .line_segment(
                [
                    egui::pos2(border_x, ctx.content_rect().top()),
                    egui::pos2(border_x, ctx.content_rect().bottom()),
                ],
                Stroke::new(1.0, GRAY_800),
            );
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
    let mut cached: Value = serde_json::from_str(&text).ok()?;
    let mut state = engine_initial_state();
    for key in ["design", "selectedColor", "selectedLength"] {
        if let Some(value) = cached.as_object_mut().and_then(|object| object.remove(key))
            && let Some(object) = state.as_object_mut()
        {
            object.insert(key.to_owned(), value);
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

fn language_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    let font = egui::FontId::new(12.0, egui::FontFamily::Proportional);
    let text_width = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), TEXT)
        .size()
        .x;
    let width = text_width + 17.3;
    let (slot, _) = ui.allocate_exact_size(egui::vec2(width, 28.0), egui::Sense::hover());
    let rect = egui::Rect::from_min_size(
        egui::pos2(slot.left(), slot.top() + 2.0),
        egui::vec2(width, 24.0),
    );
    let response = ui.interact(
        rect,
        egui::Id::unique("quadro-language"),
        egui::Sense::click(),
    );
    ui.painter().rect_filled(
        rect,
        4.0,
        if response.hovered() {
            GRAY_700
        } else {
            GRAY_800
        },
    );
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font,
        TEXT,
    );
    response
}

fn github_button(ui: &mut egui::Ui, tooltip: &str, texture: egui::TextureId) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::click());
    let response = response.on_hover_text(tooltip);
    if response.clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(
            "https://github.com/vokako/quadro-3d-designer",
        ));
    }
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let background = if response.hovered() {
            GRAY_700
        } else {
            GRAY_800
        };
        painter.rect_filled(rect, 4.0, background);
        painter.image(
            texture,
            egui::Rect::from_center_size(rect.center(), egui::vec2(16.0, 16.0)),
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }
    response
}

fn color_chip_button(
    ui: &mut egui::Ui,
    color: Color32,
    selected: bool,
    width: f32,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 32.0), egui::Sense::click());
    let radius = if selected { 6.0 * 1.15 } else { 6.0 };
    let narrow = ui.ctx().content_rect().width() < 768.0;
    let paint_rect = if selected {
        egui::Rect::from_center_size(rect.center(), rect.size() * 1.15)
    } else if narrow {
        rect.translate(egui::vec2(0.0, -0.5))
    } else {
        rect
    };
    ui.painter().rect_filled(paint_rect, radius, color);
    if selected {
        ui.painter().rect_stroke(
            paint_rect,
            radius,
            Stroke::new(if selected { 2.0 * 1.15 } else { 0.0 }, Color32::WHITE),
            egui::StrokeKind::Inside,
        );
    }
    response
}

fn random_color_button(
    ui: &mut egui::Ui,
    selected: bool,
    width: f32,
    texture: egui::TextureId,
) -> egui::Response {
    let (slot, response) = ui.allocate_exact_size(egui::vec2(width, 32.0), egui::Sense::click());
    let rect = if selected {
        egui::Rect::from_center_size(slot.center(), slot.size() * 1.15)
    } else {
        slot
    };
    let radius = if selected { 6.0 * 1.15 } else { 6.0 };
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.image(
            texture,
            rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(
                if selected { 2.0 * 1.15 } else { 0.0 },
                if selected {
                    Color32::WHITE
                } else {
                    Color32::TRANSPARENT
                },
            ),
            egui::StrokeKind::Inside,
        );
    }
    response
}

fn random_color_image() -> egui::ColorImage {
    let size = 64usize;
    let half = size as f32 * 0.5;
    let corner_radius = 12.0_f32;
    let stops = [
        [229, 62, 62],
        [236, 201, 75],
        [56, 161, 105],
        [49, 130, 206],
        [229, 62, 62],
    ];
    let mut pixels = Vec::with_capacity(size * size);
    for y in 0..size {
        for x in 0..size {
            let px = x as f32 + 0.5 - half;
            let py = y as f32 + 0.5 - half;
            let qx = (px.abs() - (half - corner_radius)).max(0.0);
            let qy = (py.abs() - (half - corner_radius)).max(0.0);
            let signed_distance = (qx * qx + qy * qy).sqrt() - corner_radius;
            let alpha = (0.5 - signed_distance).clamp(0.0, 1.0);
            let turn = px.atan2(-py).rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU;
            let position = turn * 4.0;
            let index = position.floor().min(3.0) as usize;
            let fraction = position - position.floor();
            let color = [0, 1, 2].map(|channel| {
                let from = stops[index][channel] as f32;
                let to = stops[index + 1][channel] as f32;
                (from + (to - from) * fraction).round() as u8
            });
            pixels.push(Color32::from_rgba_unmultiplied(
                color[0],
                color[1],
                color[2],
                (alpha * 255.0).round() as u8,
            ));
        }
    }
    egui::ColorImage::new([size, size], pixels)
}

fn is_highlighted(current: &[String], ids: &[String]) -> bool {
    let mut current = current.to_vec();
    let mut ids = ids.to_vec();
    current.sort();
    ids.sort();
    !ids.is_empty() && current == ids
}

fn tracked_galley(
    painter: &egui::Painter,
    text: &str,
    font: egui::FontId,
    color: Color32,
    spacing: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut format = egui::TextFormat::simple(font, color);
    format.extra_letter_spacing = spacing;
    painter.layout_job(egui::text::LayoutJob::single_section(
        text.to_owned(),
        format,
    ))
}

fn parts_header(
    ui: &mut egui::Ui,
    label: &str,
    collapsed: bool,
    height: f32,
    padding: f32,
) -> (egui::Rect, egui::Response) {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), height),
        egui::Sense::click(),
    );
    let painter = ui.painter();
    let label = label.to_uppercase();
    let galley = tracked_galley(
        painter,
        &label,
        egui::FontId::new(10.0, egui::FontFamily::Proportional),
        LABEL,
        0.5,
    );
    painter.galley(
        egui::pos2(
            rect.left() + padding,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        LABEL,
    );
    painter.text(
        egui::pos2(rect.right() - padding, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        if collapsed { "▸" } else { "▾" },
        egui::FontId::new(10.0, egui::FontFamily::Proportional),
        MUTED,
    );
    (rect, response)
}

fn parts_heading(ui: &mut egui::Ui, label: &str) {
    ui.add(
        egui::Label::new(
            egui::RichText::new(label)
                .family(semibold_family())
                .size(12.0)
                .line_height(Some(16.0))
                .color(TEXT),
        )
        .selectable(false),
    );
    ui.add_space(6.0);
}

fn row_background(ui: &egui::Ui, rect: egui::Rect, highlighted: bool, hovered: bool) {
    if highlighted || hovered {
        ui.painter().rect_filled(
            rect,
            4.0,
            if highlighted {
                Color32::from_rgba_unmultiplied(245, 158, 11, 38)
            } else {
                GRAY_800
            },
        );
    }
}

fn tube_group_row(
    ui: &mut egui::Ui,
    length: i64,
    count: usize,
    highlighted: bool,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), 22.65625),
        egui::Sense::click(),
    );
    row_background(ui, rect, highlighted, response.hovered());
    let color = if highlighted {
        Color32::from_rgb(252, 211, 77)
    } else {
        TEXT
    };
    ui.painter().text(
        egui::pos2(rect.left() + 4.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        format!("{length}cm"),
        egui::FontId::new(12.0, egui::FontFamily::Proportional),
        color,
    );
    let count_text = count.to_string();
    let count_font = egui::FontId::new(11.0, egui::FontFamily::Proportional);
    let count_color = Color32::from_rgb(115, 212, 255);
    let galley = ui
        .painter()
        .layout_no_wrap(count_text, count_font, count_color);
    let pill = egui::vec2(galley.size().x + 12.0, galley.size().y + 4.0);
    let pill_rect = egui::Rect::from_min_size(
        egui::pos2(rect.right() - 4.0 - pill.x, rect.center().y - pill.y * 0.5),
        pill,
    );
    ui.painter()
        .rect_filled(pill_rect, 4.0, Color32::from_rgb(14, 39, 60));
    ui.painter().galley(
        egui::pos2(
            pill_rect.left() + 6.0,
            pill_rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        count_color,
    );
    response
}

fn parts_color_row(
    ui: &mut egui::Ui,
    color: Color32,
    label: &str,
    count: usize,
    highlighted: bool,
    square: bool,
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 20.0), egui::Sense::click());
    row_background(ui, rect, highlighted, response.hovered());
    let dot = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 16.0, rect.center().y),
        egui::vec2(8.0, 8.0),
    );
    if square {
        ui.painter().rect_filled(dot, 4.0, color);
    } else {
        ui.painter().circle_filled(dot.center(), 4.0, color);
    }
    ui.painter().text(
        egui::pos2(rect.left() + 26.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::new(12.0, egui::FontFamily::Proportional),
        MUTED,
    );
    ui.painter().text(
        egui::pos2(rect.right(), rect.center().y),
        egui::Align2::RIGHT_CENTER,
        format!("×{count}"),
        egui::FontId::new(12.0, egui::FontFamily::Proportional),
        LABEL,
    );
    response
}

fn panel_group_row(ui: &mut egui::Ui, label: &str, highlighted: bool) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 20.0), egui::Sense::click());
    row_background(ui, rect, highlighted, response.hovered());
    ui.painter().text(
        egui::pos2(rect.left() + 4.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::new(12.0, egui::FontFamily::Proportional),
        if highlighted {
            Color32::from_rgb(252, 211, 77)
        } else {
            TEXT
        },
    );
    response
}

fn corner_part_row(
    ui: &mut egui::Ui,
    label: &str,
    count: usize,
    highlighted: bool,
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 20.0), egui::Sense::click());
    row_background(ui, rect, highlighted, response.hovered());
    let color = if highlighted {
        Color32::from_rgb(252, 211, 77)
    } else {
        TEXT
    };
    ui.painter().text(
        egui::pos2(rect.left() + 18.0, rect.center().y),
        egui::Align2::CENTER_CENTER,
        "⤹",
        egui::FontId::new(16.0, egui::FontFamily::Proportional),
        Color32::WHITE,
    );
    ui.painter().text(
        egui::pos2(rect.left() + 44.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::new(12.0, egui::FontFamily::Proportional),
        color,
    );
    ui.painter().text(
        egui::pos2(rect.right(), rect.center().y),
        egui::Align2::RIGHT_CENTER,
        format!("×{count}"),
        egui::FontId::new(12.0, egui::FontFamily::Proportional),
        LABEL,
    );
    response
}

fn connector_part_row(
    ui: &mut egui::Ui,
    label: &str,
    count: usize,
    highlighted: bool,
    directions: &[[i32; 3]],
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 40.0), egui::Sense::click());
    row_background(ui, rect, highlighted, response.hovered());
    let painter = ui.painter();
    let center = egui::pos2(rect.left() + 18.0, rect.center().y);
    let length = 11.0;
    let stroke_color = Color32::from_rgb(156, 163, 175);
    for direction in directions {
        let x = (direction[0] - direction[2]) as f32 * 0.866 * length;
        let y = ((direction[0] + direction[2]) as f32 * 0.5 - direction[1] as f32) * length;
        let end = center + egui::vec2(x, y);
        painter.line_segment([center, end], Stroke::new(2.0, stroke_color));
        painter.circle_filled(end, 1.0, stroke_color);
    }
    painter.circle_filled(center, 3.5, Color32::from_rgb(107, 114, 128));
    let color = if highlighted {
        Color32::from_rgb(252, 211, 77)
    } else {
        TEXT
    };
    painter.text(
        egui::pos2(rect.left() + 44.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(12.0),
        color,
    );
    painter.text(
        egui::pos2(rect.right(), rect.center().y),
        egui::Align2::RIGHT_CENTER,
        format!("×{count}"),
        egui::FontId::proportional(12.0),
        LABEL,
    );
    response
}

fn section(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    section_with_gap(ui, 12.0, title, add);
}

fn section_with_gap(ui: &mut egui::Ui, gap: f32, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(gap);
    let label = ui.label(
        egui::RichText::new(title.to_uppercase())
            .color(LABEL)
            .size(10.0)
            .line_height(Some(15.0))
            .extra_letter_spacing(0.5),
    );
    crate::acceptance::record(&format!("layout:section:{title}"), label.rect);
    ui.add_space(2.0);
    add(ui);
}

fn panel_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(BG)
        .inner_margin(egui::Margin::same(16))
}

#[derive(Clone, Copy)]
struct FlatButtonOptions {
    radius: u8,
    align_left: bool,
    enabled: bool,
}

const CENTER_BUTTON: FlatButtonOptions = FlatButtonOptions {
    radius: 4,
    align_left: false,
    enabled: true,
};

const LEFT_BUTTON: FlatButtonOptions = FlatButtonOptions {
    radius: 4,
    align_left: true,
    enabled: true,
};

fn flat_button(
    ui: &mut egui::Ui,
    label: &str,
    width: f32,
    height: f32,
    fill: Color32,
    foreground: Color32,
    options: FlatButtonOptions,
) -> egui::Response {
    let FlatButtonOptions {
        radius,
        align_left,
        enabled,
    } = options;
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), sense);
    let alpha = if enabled { 1.0 } else { 0.35 };
    let background = if enabled && response.hovered() && fill == GRAY_800 {
        GRAY_700
    } else if !enabled {
        opacity_blend(fill, BG, 90)
    } else {
        blend(fill, BG, alpha)
    };
    let text_color = if enabled {
        foreground
    } else {
        opacity_blend(foreground, BG, 90)
    };
    let paint_rect = if ui.ctx().content_rect().width() < 768.0 {
        rect.translate(egui::vec2(0.0, -0.5))
    } else {
        rect
    };
    ui.painter()
        .rect_filled(paint_rect, f32::from(radius), background);
    let narrow = ui.ctx().content_rect().width() < 768.0;
    let text_y = rect.center().y - if narrow { 0.5 } else { 0.0 };
    let (position, align) = if align_left {
        (
            egui::pos2(rect.left() + 12.0, text_y),
            egui::Align2::LEFT_CENTER,
        )
    } else {
        (
            egui::pos2(rect.center().x, text_y),
            egui::Align2::CENTER_CENTER,
        )
    };
    ui.painter().text(
        position,
        align,
        label,
        egui::FontId::new(12.0, egui::FontFamily::Proportional),
        text_color,
    );
    response
}

fn blend(foreground: Color32, background: Color32, alpha: f32) -> Color32 {
    let mix = |a: u8, b: u8| (f32::from(a) * alpha + f32::from(b) * (1.0 - alpha)).round() as u8;
    Color32::from_rgb(
        mix(foreground.r(), background.r()),
        mix(foreground.g(), background.g()),
        mix(foreground.b(), background.b()),
    )
}

fn opacity_blend(foreground: Color32, background: Color32, alpha: u8) -> Color32 {
    let mix = |a: u8, b: u8| {
        ((u16::from(a) * u16::from(alpha) + u16::from(b) * u16::from(255 - alpha)) / 255) as u8
    };
    Color32::from_rgb(
        mix(foreground.r(), background.r()),
        mix(foreground.g(), background.g()),
        mix(foreground.b(), background.b()),
    )
}

fn draw_mobile_scrollbar(
    ctx: &egui::Context,
    panel_rect: egui::Rect,
    offset: f32,
    content_height: f32,
    viewport_height: f32,
) {
    if content_height <= viewport_height + 0.5 {
        return;
    }
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::unique("quadro-mobile-scrollbar"),
    ));
    let top = panel_rect.top().floor();
    let bottom = panel_rect.bottom().floor() - 1.0;
    painter.rect_filled(
        egui::Rect::from_min_max(
            egui::pos2(panel_rect.left(), top),
            egui::pos2(panel_rect.right(), top + 1.0),
        ),
        0.0,
        GRAY_800,
    );
    let track = egui::Rect::from_min_max(
        egui::pos2(panel_rect.right() - 15.0, top + 1.0),
        egui::pos2(panel_rect.right(), bottom),
    );
    painter.rect_filled(track, 0.0, Color32::from_rgb(252, 252, 252));
    let gray = Color32::from_rgb(139, 139, 139);
    let center_x = track.center().x - 0.5;
    painter.add(egui::Shape::convex_polygon(
        vec![
            egui::pos2(center_x - 1.5, track.top() + 6.0),
            egui::pos2(center_x + 1.5, track.top() + 6.0),
            egui::pos2(center_x + 3.5, track.top() + 12.0),
            egui::pos2(center_x - 3.5, track.top() + 12.0),
        ],
        gray,
        Stroke::NONE,
    ));
    painter.add(egui::Shape::convex_polygon(
        vec![
            egui::pos2(center_x - 3.5, track.bottom() - 10.5),
            egui::pos2(center_x + 3.5, track.bottom() - 10.5),
            egui::pos2(center_x + 1.5, track.bottom() - 4.5),
            egui::pos2(center_x - 1.5, track.bottom() - 4.5),
        ],
        gray,
        Stroke::NONE,
    ));

    let usable_top = track.top() + 18.0;
    let usable_bottom = track.bottom() - 18.0;
    let usable_height = (usable_bottom - usable_top).max(1.0);
    let client_height = viewport_height + 32.0;
    let scroll_height = content_height + 32.0;
    let thumb_height =
        (usable_height * client_height / scroll_height + 1.0).clamp(24.0, usable_height);
    let max_offset = (content_height - viewport_height).max(1.0);
    let thumb_top =
        usable_top + (usable_height - thumb_height) * (offset / max_offset).clamp(0.0, 1.0);
    painter.rect_filled(
        egui::Rect::from_min_size(
            egui::pos2(center_x - 4.5, thumb_top),
            egui::vec2(9.0, thumb_height),
        ),
        4.5,
        gray,
    );
}

fn file_button(
    ui: &mut egui::Ui,
    label: &str,
    fill: Color32,
    foreground: Color32,
) -> egui::Response {
    flat_button(
        ui,
        label,
        ui.available_width(),
        28.0,
        fill,
        foreground,
        LEFT_BUTTON,
    )
}

fn observed_file_button(
    ui: &mut egui::Ui,
    key: &str,
    label: &str,
    fill: Color32,
    foreground: Color32,
) -> bool {
    let response = file_button(ui, label, fill, foreground);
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
    style.spacing.scroll.fade.strength = 0.0;
    style.text_styles.insert(
        egui::TextStyle::Body,
        egui::FontId::new(12.0, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        egui::FontId::new(12.0, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Small,
        egui::FontId::new(10.0, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Heading,
        egui::FontId::new(16.0, bold_family()),
    );
    style.visuals.widgets.inactive.weak_bg_fill = GRAY_800;
    style.visuals.widgets.inactive.bg_fill = GRAY_800;
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    style.visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(4);
    style.visuals.widgets.hovered.weak_bg_fill = GRAY_700;
    style.visuals.widgets.hovered.bg_fill = GRAY_700;
    style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    style.visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(4);
    style.visuals.widgets.active.weak_bg_fill = GRAY_700;
    style.visuals.widgets.active.bg_fill = GRAY_700;
    style.visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    style.visuals.widgets.active.bg_stroke = Stroke::NONE;
    style.visuals.widgets.active.corner_radius = egui::CornerRadius::same(4);
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(8.0, 4.0);
    style.spacing.scroll.bar_width = 6.0;
    ctx.set_global_style(style);
    ctx.all_styles_mut(|style| style.spacing.scroll.fade.strength = 0.0);
}

fn install_cjk_font(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let mut fallback = fonts
        .families
        .get(&egui::FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let regular = "Quadro Selawik Regular".to_owned();
    let semibold = "Quadro Selawik Semibold".to_owned();
    let bold = "Quadro Selawik Bold".to_owned();
    let cjk = "Quadro CJK".to_owned();
    let zoom = "Quadro Zoom Glyphs".to_owned();
    fonts.font_data.insert(
        regular.clone(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/Selawik-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        semibold.clone(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/Selawik-Semibold.ttf"
        ))),
    );
    fonts.font_data.insert(
        bold.clone(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/Selawik-Bold.ttf"
        ))),
    );
    fonts.font_data.insert(
        cjk.clone(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/NotoSansCJKsc-Editor.otf"
        ))),
    );
    fonts.font_data.insert(
        zoom.clone(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/Ubuntu-Light-Zoom.ttf"
        ))),
    );
    let proportional = fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default();
    proportional.clear();
    proportional.extend([regular.clone(), cjk.clone(), zoom.clone()]);
    proportional.append(&mut fallback);
    fonts.families.insert(
        egui::FontFamily::Name(FONT_SEMIBOLD.into()),
        vec![semibold.clone(), cjk.clone()]
            .into_iter()
            .chain(
                fonts.families[&egui::FontFamily::Proportional]
                    .iter()
                    .cloned(),
            )
            .collect(),
    );
    fonts.families.insert(
        egui::FontFamily::Name(FONT_BOLD.into()),
        vec![bold, cjk]
            .into_iter()
            .chain(
                fonts.families[&egui::FontFamily::Proportional]
                    .iter()
                    .cloned(),
            )
            .collect(),
    );
    ctx.set_fonts(fonts);
}

fn semibold_family() -> egui::FontFamily {
    egui::FontFamily::Name(FONT_SEMIBOLD.into())
}

fn bold_family() -> egui::FontFamily {
    egui::FontFamily::Name(FONT_BOLD.into())
}
