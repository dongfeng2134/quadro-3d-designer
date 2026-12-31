use crate::camera::{Camera, Ray};
use crate::model::{
    ConnectorView, DesignView, QDF_SCALE, SlideView, TubeView, selection_center, snap_delta,
    translated_design,
};
use crate::scene::{ArrowMeshSpec, SceneEmphasis, SceneMesh, Vertex, grid_vertices};
use bytemuck::{Pod, Zeroable};
use eframe::egui::{self, Color32, CursorIcon, Pos2, Rect, Sense, Stroke};
use egui_wgpu::wgpu::{self, util::DeviceExt};
use glam::{Mat4, Vec2, Vec3};
use serde_json::Value;
use std::sync::Arc;
use wasm_bindgen::JsCast;

const HANDLE_PIXELS: f32 = 13.0;
const DRAG_THRESHOLD: f32 = 4.0;
const CLICK_SLOP: f32 = 10.0;
const AXIS_COLORS: [Color32; 3] = [
    Color32::from_rgb(239, 68, 68),
    Color32::from_rgb(34, 197, 94),
    Color32::from_rgb(59, 130, 246),
];
const ZOOM_STEP: f32 = 0.93;
const ARROW_HOVER_SCALE: f32 = 1.4;
const MSAA_SAMPLES: u32 = 4;

const PRESENT_WGSL: &str = r#"
struct PresentOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn present_vertex(@builtin(vertex_index) index: u32) -> PresentOut {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    var uvs = array<vec2<f32>, 3>(
        vec2<f32>(0.0, 1.0),
        vec2<f32>(2.0, 1.0),
        vec2<f32>(0.0, -1.0),
    );
    return PresentOut(vec4<f32>(positions[index], 0.0, 1.0), uvs[index]);
}

@group(0) @binding(0) var source_texture: texture_2d<f32>;
@group(0) @binding(1) var source_sampler: sampler;

@fragment
fn present_fragment(input: PresentOut) -> @location(0) vec4<f32> {
    return textureSample(source_texture, source_sampler, input.uv);
}
"#;

#[derive(Clone)]
pub enum ViewportAction {
    Select {
        id: Option<String>,
        additive: bool,
    },
    SelectMany {
        ids: Vec<String>,
        additive: bool,
    },
    AddDirection {
        connector_id: String,
        direction: [f64; 3],
    },
    DeleteSelected,
    CommitDesign {
        design: Value,
    },
}

pub struct ViewportInput<'a> {
    pub design: &'a DesignView,
    pub selected: &'a [String],
    pub highlighted: &'a [String],
    pub selected_id: Option<&'a str>,
    pub diagonal: bool,
    pub touch_device: bool,
    pub language_zh: bool,
    pub panel_first: Option<&'a str>,
    pub slide_first: Option<&'a str>,
    pub bridge_first: Option<&'a str>,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct CameraUniform {
    matrix: [[f32; 4]; 4],
    grid_origin: [f32; 4],
    camera_pos: [f32; 4],
}

#[derive(Clone)]
struct TransformDrag {
    axis: usize,
    pointer_start: Pos2,
    source: DesignView,
    selected: Vec<String>,
    applied: [f64; 3],
    preview: DesignView,
}

#[derive(Clone)]
struct ScreenArrow {
    direction: [f64; 3],
    anchor: Pos2,
    shaft: [Pos2; 2],
    tip: Pos2,
    label: &'static str,
}

pub struct Viewport {
    camera: Camera,
    revision: u64,
    paint_revision: u64,
    vertices: Arc<Vec<Vertex>>,
    marquee_start: Option<Pos2>,
    drag: Option<TransformDrag>,
    connector_arrows: bool,
    hovered_arrow: Option<usize>,
    touch_selection_mode: bool,
    marquee_additive: bool,
    hovered_id: Option<String>,
    emphasis_key: String,
    gizmo_textures: Option<GizmoTextures>,
}

impl Default for Viewport {
    fn default() -> Self {
        Self {
            camera: Camera::default(),
            revision: u64::MAX,
            paint_revision: 0,
            vertices: Arc::new(Vec::new()),
            marquee_start: None,
            drag: None,
            connector_arrows: false,
            hovered_arrow: None,
            touch_selection_mode: false,
            marquee_additive: false,
            hovered_id: None,
            emphasis_key: String::new(),
            gizmo_textures: None,
        }
    }
}

impl Viewport {
    pub fn zoom_in(&mut self) {
        self.camera.zoom_by(1.0 / ZOOM_STEP);
    }

    pub fn zoom_out(&mut self) {
        self.camera.zoom_by(ZOOM_STEP);
    }

    pub fn toggle_touch_selection(&mut self) {
        self.touch_selection_mode = !self.touch_selection_mode;
        self.marquee_start = None;
        self.marquee_additive = false;
    }

    pub fn touch_selection_mode(&self) -> bool {
        self.touch_selection_mode
    }

    pub fn hovered_id(&self) -> Option<&str> {
        self.hovered_id.as_deref()
    }

    pub fn set_pivot(&mut self, design: &DesignView, selected_id: &str) {
        if let Some(center) = selected_object_center(design, selected_id) {
            self.camera.set_target(center);
        }
    }

    fn select_at_position(
        &mut self,
        design: &DesignView,
        position: Pos2,
        rect: Rect,
        additive: bool,
        selected_id: Option<&str>,
    ) -> ViewportAction {
        let ray = self.camera.ray(position, rect);
        let id = pick_object(design, ray);
        if !additive
            && let Some(id) = id.as_deref()
            && design.connectors.iter().any(|connector| connector.id == id)
        {
            self.connector_arrows = if selected_id == Some(id) {
                !self.connector_arrows
            } else {
                true
            };
            self.hovered_arrow = None;
        } else {
            self.connector_arrows = false;
            self.hovered_arrow = None;
        }
        ViewportAction::Select { id, additive }
    }

    pub fn set_scene(&mut self, revision: u64) {
        if revision == self.revision {
            return;
        }
        self.revision = revision;
        self.emphasis_key.clear();
        self.paint_revision = self.paint_revision.wrapping_add(1);
    }

    pub fn show(&mut self, ui: &mut egui::Ui, input: ViewportInput<'_>) -> Option<ViewportAction> {
        let ViewportInput {
            design,
            selected,
            highlighted,
            selected_id,
            diagonal,
            touch_device,
            language_zh,
            panel_first,
            slide_first,
            bridge_first,
        } = input;
        let size = ui.available_size();
        let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
        if rect.width() <= 1.0 || rect.height() <= 10.0 {
            return None;
        }

        let selected_connector = selected_id.and_then(|id| {
            design
                .connectors
                .iter()
                .find(|connector| connector.id == id)
        });
        if selected_connector.is_none() {
            self.connector_arrows = false;
            self.hovered_arrow = None;
        }
        let pointer = response
            .interact_pointer_pos()
            .or_else(|| response.hover_pos());
        let (has_touches, multi_touch, scroll, primary_pressed, primary_released) =
            ui.input(|input| {
                (
                    input.any_touches(),
                    input.multi_touch(),
                    input.smooth_scroll_delta.y,
                    input.pointer.primary_pressed(),
                    input.pointer.primary_released(),
                )
            });
        let additive = ui.input(|input| {
            input.modifiers.shift || input.modifiers.ctrl || input.modifiers.command
        });
        let alt = ui.input(|input| input.modifiers.alt);

        let zoom_plus_rect = Rect::from_min_size(
            egui::pos2(rect.right() - 52.0, rect.bottom() - 92.0),
            egui::vec2(36.0, 36.0),
        );
        let zoom_minus_rect = Rect::from_min_size(
            egui::pos2(rect.right() - 52.0, rect.bottom() - 52.0),
            egui::vec2(36.0, 36.0),
        );
        let touch_mode_rect = Rect::from_min_size(
            egui::pos2(rect.right() - 152.0, rect.bottom() - 52.0),
            egui::vec2(88.0, 36.0),
        );
        let pivot_rect = selected_id.map(|_| {
            let top = if touch_device {
                rect.bottom() - 96.0
            } else {
                rect.bottom() - 52.0
            };
            Rect::from_min_size(
                egui::pos2(rect.right() - 152.0, top),
                egui::vec2(88.0, 36.0),
            )
        });
        let delete_rect = selected_id
            .and_then(|id| selected_delete_center(design, id))
            .and_then(|center| self.camera.project(center, rect))
            .map(|center| Rect::from_center_size(center, egui::vec2(24.0, 24.0)));
        let pointer_over_control = pointer.is_some_and(|position| {
            zoom_plus_rect.contains(position)
                || zoom_minus_rect.contains(position)
                || (touch_device && touch_mode_rect.contains(position))
                || pivot_rect.is_some_and(|control| control.contains(position))
                || delete_rect.is_some_and(|control| control.contains(position))
        });
        let allow_marquee = !has_touches || self.touch_selection_mode;
        if allow_marquee
            && primary_pressed
            && !pointer_over_control
            && let Some(position) = pointer
        {
            self.marquee_start = Some(position);
        }

        let arrow_connector = if self.connector_arrows {
            selected_connector
        } else {
            None
        };
        let arrow_views = if let Some(connector) = arrow_connector {
            screen_arrows(&self.camera, rect, design, connector, diagonal).unwrap_or_default()
        } else {
            Vec::new()
        };
        let mut arrow_action = None;
        for arrow in &arrow_views {
            crate::acceptance::record(
                &format!("viewport:arrow:{}", arrow.label),
                Rect::from_center_size(arrow.tip, egui::vec2(20.0, 20.0)),
            );
        }
        let hovered_arrow = pointer.and_then(|position| {
            arrow_views
                .iter()
                .enumerate()
                .filter_map(|(index, arrow)| {
                    let scale = if self.hovered_arrow == Some(index) {
                        ARROW_HOVER_SCALE
                    } else {
                        1.0
                    };
                    arrow_hit_score(arrow, position, scale).map(|score| (score, index))
                })
                .min_by(|left, right| left.0.total_cmp(&right.0))
                .map(|(_, index)| index)
        });
        self.hovered_arrow = hovered_arrow;
        if response.clicked_by(egui::PointerButton::Primary)
            && !pointer_over_control
            && let Some(index) = self.hovered_arrow
            && let Some(arrow) = arrow_views.get(index)
        {
            arrow_action = Some(ViewportAction::AddDirection {
                connector_id: selected_id.unwrap_or_default().to_owned(),
                direction: arrow.direction,
            });
            self.connector_arrows = false;
            self.hovered_arrow = None;
            self.marquee_start = None;
        }

        if selected.len() >= 2
            && self.drag.is_none()
            && arrow_action.is_none()
            && let Some((axis, _)) =
                pointer.and_then(|position| self.hit_handle(position, rect, design, selected))
            && (response.drag_started_by(egui::PointerButton::Primary)
                || ui.input(|input| input.pointer.primary_pressed()))
        {
            self.drag = Some(TransformDrag {
                axis,
                pointer_start: pointer.unwrap_or(rect.center()),
                source: design.clone(),
                selected: selected.to_vec(),
                applied: [0.0; 3],
                preview: design.clone(),
            });
            self.marquee_start = None;
        }

        if self.drag.is_none() && arrow_action.is_none() && !self.touch_selection_mode {
            if let Some(multi_touch) = multi_touch {
                self.camera.zoom_by(multi_touch.zoom_delta);
                self.camera.pan(Vec2::new(
                    multi_touch.translation_delta.x,
                    multi_touch.translation_delta.y,
                ));
            } else {
                if has_touches && response.dragged_by(egui::PointerButton::Primary) {
                    let delta = response.drag_delta();
                    self.camera.orbit(Vec2::new(delta.x, delta.y));
                }
                if response.dragged_by(egui::PointerButton::Secondary) && !pointer_over_control {
                    let delta = response.drag_delta();
                    self.camera.orbit(Vec2::new(delta.x, delta.y));
                }
                if response.dragged_by(egui::PointerButton::Middle) && !pointer_over_control {
                    let delta = response.drag_delta();
                    self.camera.pan(Vec2::new(delta.x, delta.y));
                }
                if response.hovered() && scroll != 0.0 && !pointer_over_control {
                    self.camera.zoom(scroll);
                }
            }
        }

        let mut action = arrow_action;
        let mut marquee: Option<Rect> = None;
        let mut finished_drag = false;
        if let Some(drag) = &mut self.drag {
            let current = pointer.unwrap_or(drag.pointer_start);
            let delta = current - drag.pointer_start;
            let center = selection_center(&drag.source, &drag.selected).unwrap_or([0.0, 0.0, 0.0]);
            let center_scene = qdf_point(center);
            let axis_vec = axis_scene(drag.axis) * 0.45;
            let start = self
                .camera
                .project(center_scene, rect)
                .unwrap_or(rect.center());
            let end = self
                .camera
                .project(center_scene + axis_vec, rect)
                .unwrap_or(start + egui::vec2(40.0, 0.0));
            let axis_screen = end - start;
            if axis_screen.length_sq() > 0.01 {
                let amount = delta.dot(axis_screen) / axis_screen.length_sq();
                let raw_world = [0.0, 0.0, 0.0];
                let mut raw_qdf = raw_world;
                raw_qdf[drag.axis] = amount as f64 * 450.0;
                let snapped = snap_delta(raw_qdf, alt);
                if snapped != drag.applied {
                    drag.applied = snapped;
                    drag.preview = translated_design(&drag.source, &drag.selected, snapped);
                }
            }
            if !ui.input(|input| input.pointer.primary_down()) {
                let preview = drag.preview.clone();
                let changed = drag.applied.iter().any(|value| *value != 0.0);
                self.drag = None;
                if changed {
                    if let Ok(design) = serde_json::to_value(preview) {
                        action = Some(ViewportAction::CommitDesign { design });
                    }
                } else {
                    finished_drag = true;
                }
            }
        }

        if self.drag.is_none() && action.is_none() && !finished_drag {
            if allow_marquee
                && response.drag_started_by(egui::PointerButton::Primary)
                && !pointer_over_control
            {
                if self.marquee_start.is_none() {
                    self.marquee_start = response.interact_pointer_pos();
                }
                self.marquee_additive = self.touch_selection_mode && has_touches;
            }
            if let (Some(start), Some(current)) =
                (self.marquee_start, response.interact_pointer_pos())
            {
                let selection = Rect::from_two_pos(start, current);
                if selection.width() > DRAG_THRESHOLD || selection.height() > DRAG_THRESHOLD {
                    marquee = Some(selection.intersect(rect));
                }
            }
            let clicked = response
                .clicked_by(egui::PointerButton::Primary)
                .then(|| response.interact_pointer_pos())
                .flatten();
            let released =
                response.drag_stopped_by(egui::PointerButton::Primary) || primary_released;
            if let Some(start) = clicked {
                if !pointer_over_control && !(has_touches && self.touch_selection_mode) {
                    action =
                        Some(self.select_at_position(design, start, rect, additive, selected_id));
                }
                self.marquee_start = None;
                self.marquee_additive = false;
            } else if released
                && let (Some(start), Some(end)) = (
                    self.marquee_start.take(),
                    response.interact_pointer_pos().or(pointer),
                )
            {
                if !pointer_over_control {
                    let suppress_click = has_touches && self.touch_selection_mode;
                    let distance = start.distance(end);
                    let object_click = !suppress_click
                        && distance <= CLICK_SLOP
                        && pick_object(design, self.camera.ray(start, rect)).is_some();
                    if object_click || (!suppress_click && distance <= DRAG_THRESHOLD) {
                        action = Some(self.select_at_position(
                            design,
                            start,
                            rect,
                            additive || self.marquee_additive,
                            selected_id,
                        ));
                    } else if distance > DRAG_THRESHOLD {
                        let ids = select_in_rect(
                            design,
                            &self.camera,
                            Rect::from_two_pos(start, end),
                            rect,
                        );
                        action = Some(ViewportAction::SelectMany {
                            ids,
                            additive: additive || self.marquee_additive,
                        });
                        self.connector_arrows = false;
                        self.hovered_arrow = None;
                    }
                }
                self.marquee_additive = false;
            } else if response.clicked_by(egui::PointerButton::Secondary)
                && response.interact_pointer_pos().is_some()
            {
                let ray = self.camera.ray(
                    response.interact_pointer_pos().unwrap_or(rect.center()),
                    rect,
                );
                if pick_object(design, ray).is_none() {
                    action = Some(ViewportAction::Select {
                        id: None,
                        additive: false,
                    });
                    self.connector_arrows = false;
                    self.hovered_arrow = None;
                }
            }
            if primary_released {
                self.marquee_start = None;
                self.marquee_additive = false;
            }
        }

        let arrow_anchor_id = match &action {
            Some(ViewportAction::Select {
                id: Some(id),
                additive: false,
            }) if design
                .connectors
                .iter()
                .any(|connector| connector.id == *id) =>
            {
                Some(id.as_str())
            }
            _ => selected_id,
        };
        let render_arrow_connector = if self.connector_arrows {
            arrow_anchor_id.and_then(|id| {
                design
                    .connectors
                    .iter()
                    .find(|connector| connector.id == id)
            })
        } else {
            None
        };
        let arrow_specs = render_arrow_connector
            .map(|connector| {
                let origin = qdf_point(connector.position);
                connector_arrow_specs(design, connector, diagonal)
                    .into_iter()
                    .enumerate()
                    .map(|(index, (direction, color, _))| {
                        let hovered = self.hovered_arrow == Some(index);
                        ArrowMeshSpec {
                            origin,
                            direction: Vec3::new(
                                direction[0] as f32,
                                direction[1] as f32,
                                direction[2] as f32,
                            )
                            .normalize_or_zero(),
                            color: [
                                f32::from(color.r()) / 255.0,
                                f32::from(color.g()) / 255.0,
                                f32::from(color.b()) / 255.0,
                            ],
                            scale: if hovered { ARROW_HOVER_SCALE } else { 1.0 },
                            hovered,
                        }
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();

        if self.drag.is_none() {
            let hovered = if !pointer_over_control && response.hovered() {
                pointer.and_then(|position| pick_object(design, self.camera.ray(position, rect)))
            } else {
                None
            };
            self.hovered_id = hovered.clone();
            let emphasis_key = format!(
                "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
                selected.join(","),
                highlighted.join(","),
                hovered.as_deref().unwrap_or_default(),
                panel_first.unwrap_or_default(),
                slide_first.unwrap_or_default(),
                bridge_first.unwrap_or_default(),
                self.connector_arrows,
                diagonal,
                arrow_specs.len(),
                self.hovered_arrow.unwrap_or(usize::MAX),
            );
            if emphasis_key != self.emphasis_key {
                self.emphasis_key = emphasis_key;
                self.paint_revision = self.paint_revision.wrapping_add(1);
                self.vertices = Arc::new(
                    SceneMesh::from_design_with(
                        design,
                        SceneEmphasis {
                            selected,
                            highlighted,
                            hovered: hovered.as_deref(),
                            panel_first,
                            slide_first,
                            bridge_first,
                            camera_eye: self.camera.eye(),
                            arrows: &arrow_specs,
                        },
                        self.revision,
                    )
                    .vertices,
                );
            }
        }

        let camera_eye = self.camera.eye();
        let drag_vertices = self.drag.as_ref().map(|drag| {
            Arc::new(
                SceneMesh::from_design_with(
                    &drag.preview,
                    SceneEmphasis {
                        selected,
                        highlighted,
                        hovered: None,
                        panel_first: None,
                        slide_first: None,
                        bridge_first: None,
                        camera_eye,
                        arrows: &[],
                    },
                    0,
                )
                .vertices,
            )
        });
        let (vertices, revision) = if let Some(vertices) = drag_vertices {
            self.paint_revision = self.paint_revision.wrapping_add(1);
            (vertices, self.paint_revision)
        } else {
            (Arc::clone(&self.vertices), self.paint_revision)
        };
        let matrix = self.camera.matrix(Vec2::new(rect.width(), rect.height()));
        let eye = self.camera.eye();
        let pixels_per_point = ui.ctx().pixels_per_point();
        let viewport_pixels = [
            (rect.width() * pixels_per_point).round().max(1.0) as u32,
            (rect.height() * pixels_per_point).round().max(1.0) as u32,
        ];
        ui.painter().add(egui_wgpu::Callback::new_paint_callback(
            rect,
            Paint {
                matrix,
                grid_origin: [eye.x, 0.0, eye.z, 0.0],
                camera_pos: [eye.x, eye.y, eye.z, 0.0],
                viewport_pixels,
                revision,
                vertices,
            },
        ));

        if let Some(selection) = marquee {
            let painter = ui.painter().with_clip_rect(rect);
            painter.rect_filled(
                selection,
                0.0,
                Color32::from_rgba_unmultiplied(56, 189, 248, 36),
            );
            painter.rect_stroke(
                selection,
                0.0,
                Stroke::new(1.0, Color32::from_rgb(56, 189, 248)),
                egui::StrokeKind::Inside,
            );
        }
        if selected.len() >= 2 {
            self.paint_gizmo(ui, rect, design, selected);
        }
        if self.gizmo_textures.is_none() {
            self.gizmo_textures = GizmoTextures::load(ui.ctx());
        }
        let camera = self.camera;
        paint_axes(ui, rect, camera, self.gizmo_textures.as_mut());

        let button_fill = Color32::from_rgb(70, 79, 92);
        let zoom_plus = zoom_button(ui, zoom_plus_rect, "+", "quadro-zoom-in");
        crate::acceptance::record("viewport:zoom-in", zoom_plus.rect);
        if zoom_plus.clicked() {
            self.zoom_in();
        }
        let zoom_minus = zoom_button(ui, zoom_minus_rect, "−", "quadro-zoom-out");
        crate::acceptance::record("viewport:zoom-out", zoom_minus.rect);
        if zoom_minus.clicked() {
            self.zoom_out();
        }

        if touch_device {
            let label = if self.touch_selection_mode {
                if language_zh {
                    "退出框选"
                } else {
                    "Exit selection"
                }
            } else if language_zh {
                "框选模式"
            } else {
                "Box select"
            };
            let button = ui.put(
                touch_mode_rect,
                egui::Button::new(egui::RichText::new(label).size(11.0))
                    .fill(if self.touch_selection_mode {
                        Color32::from_rgb(2, 132, 199)
                    } else {
                        button_fill
                    })
                    .stroke(Stroke::NONE),
            );
            crate::acceptance::record("viewport:box-select", button.rect);
            if button.clicked() {
                self.toggle_touch_selection();
            }
            ui.ctx().set_cursor_icon(if pointer_over_control {
                CursorIcon::PointingHand
            } else {
                CursorIcon::Default
            });
        }

        if let Some(pivot_rect) = pivot_rect {
            let pivot = ui.put(
                pivot_rect,
                egui::Button::new(egui::RichText::new("Set as Pivot").size(11.0))
                    .fill(button_fill)
                    .stroke(Stroke::NONE),
            );
            crate::acceptance::record("viewport:pivot", pivot.rect);
            if pivot.clicked()
                && let Some(id) = selected_id
            {
                self.set_pivot(design, id);
            }
        }

        if let Some(delete_rect) = delete_rect {
            let delete = ui.put(
                delete_rect,
                egui::Button::new(egui::RichText::new("×").size(16.0))
                    .fill(Color32::from_rgb(153, 27, 27))
                    .stroke(Stroke::NONE),
            );
            crate::acceptance::record("viewport:delete", delete.rect);
            if delete.clicked() {
                action = Some(ViewportAction::DeleteSelected);
            }
        }

        if !pointer_over_control
            && response.hovered()
            && self.drag.is_none()
            && let Some(position) = pointer
        {
            let ray = self.camera.ray(position, rect);
            ui.ctx().set_cursor_icon(
                if self.hovered_arrow.is_some() || pick_object(design, ray).is_some() {
                    CursorIcon::PointingHand
                } else {
                    CursorIcon::Default
                },
            );
        }

        action
    }

    fn hit_handle(
        &self,
        pointer: Pos2,
        rect: Rect,
        design: &DesignView,
        selected: &[String],
    ) -> Option<(usize, Pos2)> {
        let center = selection_center(design, selected)?;
        let center_scene = qdf_point(center);
        let origin = self.camera.project(center_scene, rect)?;
        for axis in 0..3 {
            let tip = self
                .camera
                .project(center_scene + axis_scene(axis) * 0.45, rect)?;
            if distance_to_segment(pointer, origin, tip) <= HANDLE_PIXELS {
                return Some((axis, tip));
            }
        }
        None
    }

    fn paint_gizmo(&self, ui: &mut egui::Ui, rect: Rect, design: &DesignView, selected: &[String]) {
        let Some(center) = selection_center(design, selected) else {
            return;
        };
        let center_scene = qdf_point(center);
        let Some(origin) = self.camera.project(center_scene, rect) else {
            return;
        };
        let painter = ui.painter().with_clip_rect(rect);
        for (axis, base_color) in AXIS_COLORS.iter().enumerate() {
            let Some(tip) = self
                .camera
                .project(center_scene + axis_scene(axis) * 0.45, rect)
            else {
                continue;
            };
            let color = if self.drag.as_ref().is_some_and(|drag| drag.axis == axis) {
                Color32::WHITE
            } else {
                *base_color
            };
            painter.line_segment([origin, tip], Stroke::new(3.0, color));
            painter.circle_filled(tip, 7.0, color);
        }
    }
}

fn qdf_point(point: [f64; 3]) -> Vec3 {
    Vec3::new(
        point[0] as f32 * QDF_SCALE as f32,
        point[1] as f32 * QDF_SCALE as f32,
        point[2] as f32 * QDF_SCALE as f32,
    )
}

fn point_key(point: [f64; 3]) -> [i64; 3] {
    [
        point[0].round() as i64,
        point[1].round() as i64,
        point[2].round() as i64,
    ]
}

fn axis_scene(axis: usize) -> Vec3 {
    match axis {
        0 => Vec3::X,
        1 => Vec3::Y,
        _ => Vec3::Z,
    }
}

fn distance_to_segment(point: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    if ab.length_sq() < 0.01 {
        return point.distance(a);
    }
    let t = ((point - a).dot(ab) / ab.length_sq()).clamp(0.0, 1.0);
    point.distance(a + ab * t)
}

fn arrow_hit_score(arrow: &ScreenArrow, pointer: Pos2, scale: f32) -> Option<f32> {
    if pointer.distance(arrow.anchor) <= 14.0 * scale {
        return None;
    }
    let scale_around_anchor = |point: Pos2| arrow.anchor + (point - arrow.anchor) * scale;
    let shaft_start = scale_around_anchor(arrow.shaft[0]);
    let shaft_end = scale_around_anchor(arrow.shaft[1]);
    let tip = scale_around_anchor(arrow.tip);
    let shaft_distance = distance_to_segment(pointer, shaft_start, shaft_end);
    let tip_distance = pointer.distance(tip);
    (shaft_distance <= 8.0 * scale || tip_distance <= 10.0 * scale)
        .then_some(shaft_distance.min(tip_distance))
}

fn selected_object_center(design: &DesignView, id: &str) -> Option<Vec3> {
    if let Some(tube) = design.tubes.iter().find(|tube| tube.id == id) {
        return Some((qdf_point(tube.position) + qdf_point(tube.far_point())) * 0.5);
    }
    if let Some(connector) = design.connectors.iter().find(|item| item.id == id) {
        return Some(qdf_point(connector.position));
    }
    design
        .panels
        .iter()
        .find(|panel| panel.id == id)
        .map(|panel| panel.corners.map(qdf_point).into_iter().sum::<Vec3>() * 0.25)
}

fn selected_delete_center(design: &DesignView, id: &str) -> Option<Vec3> {
    if design.tubes.iter().any(|tube| tube.id == id) {
        return selected_object_center(design, id);
    }
    design
        .panels
        .iter()
        .find(|panel| panel.id == id)
        .and_then(|_| selected_object_center(design, id))
}

fn connector_arrow_specs(
    design: &DesignView,
    connector: &ConnectorView,
    diagonal: bool,
) -> Vec<([f64; 3], Color32, &'static str)> {
    let here = point_key(connector.position);
    if design
        .corners
        .iter()
        .any(|corner| point_key(corner.joint_pos) == here)
    {
        return Vec::new();
    }
    if !diagonal {
        let is_axis =
            |direction: [f64; 3]| direction.iter().filter(|value| value.abs() > 1e-6).count() == 1;
        let mut reference = None;
        for corner in &design.corners {
            if point_key(corner.socket_pos) == here && !is_axis(corner.dir) {
                reference = Some(corner.dir);
                break;
            }
        }
        if reference.is_none() {
            for tube in &design.tubes {
                if tube.curved.unwrap_or(false) || point_key(tube.far_point()) != here {
                    continue;
                }
                let vector = [
                    tube.far_point()[0] - tube.position[0],
                    tube.far_point()[1] - tube.position[1],
                    tube.far_point()[2] - tube.position[2],
                ];
                let length =
                    (vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]).sqrt();
                if length > 0.0 {
                    let normalized = [vector[0] / length, vector[1] / length, vector[2] / length];
                    if !is_axis(normalized) {
                        reference = Some(normalized);
                        break;
                    }
                }
            }
        }
        if let Some(reference) = reference {
            let r = Vec3::new(
                reference[0] as f32,
                reference[1] as f32,
                reference[2] as f32,
            )
            .normalize_or_zero();
            let absolute = r.abs();
            let axis = if absolute.x <= absolute.y && absolute.x <= absolute.z {
                Vec3::X
            } else if absolute.y <= absolute.z {
                Vec3::Y
            } else {
                Vec3::Z
            };
            let u = r.cross(axis).normalize_or_zero();
            let w = r.cross(u).normalize_or_zero();
            let value = |vector: Vec3| [vector.x as f64, vector.y as f64, vector.z as f64];
            return vec![
                (value(r), Color32::WHITE, "fwd"),
                (value(u), Color32::from_rgb(136, 170, 255), "+u"),
                (value(-u), Color32::from_rgb(136, 170, 255), "-u"),
                (value(w), Color32::from_rgb(136, 170, 255), "+w"),
                (value(-w), Color32::from_rgb(136, 170, 255), "-w"),
            ];
        }
        return vec![
            ([1.0, 0.0, 0.0], Color32::from_rgb(239, 68, 68), "+X"),
            ([-1.0, 0.0, 0.0], Color32::from_rgb(248, 113, 113), "-X"),
            ([0.0, 1.0, 0.0], Color32::from_rgb(34, 197, 94), "+Y"),
            ([0.0, -1.0, 0.0], Color32::from_rgb(134, 239, 172), "-Y"),
            ([0.0, 0.0, 1.0], Color32::from_rgb(59, 130, 246), "+Z"),
            ([0.0, 0.0, -1.0], Color32::from_rgb(147, 197, 253), "-Z"),
        ];
    }

    let s = std::f64::consts::FRAC_1_SQRT_2;
    let diagonals = [
        ([s, s, 0.0], Color32::from_rgb(245, 158, 11), "+X+Y"),
        ([s, -s, 0.0], Color32::from_rgb(217, 119, 6), "+X-Y"),
        ([-s, s, 0.0], Color32::from_rgb(251, 191, 36), "-X+Y"),
        ([-s, -s, 0.0], Color32::from_rgb(180, 83, 9), "-X-Y"),
        ([0.0, s, s], Color32::from_rgb(16, 185, 129), "+Y+Z"),
        ([0.0, s, -s], Color32::from_rgb(5, 150, 105), "+Y-Z"),
        ([0.0, -s, s], Color32::from_rgb(52, 211, 153), "-Y+Z"),
        ([0.0, -s, -s], Color32::from_rgb(4, 120, 87), "-Y-Z"),
        ([s, 0.0, s], Color32::from_rgb(99, 102, 241), "+X+Z"),
        ([s, 0.0, -s], Color32::from_rgb(79, 70, 229), "+X-Z"),
        ([-s, 0.0, s], Color32::from_rgb(129, 140, 248), "-X+Z"),
        ([-s, 0.0, -s], Color32::from_rgb(67, 56, 202), "-X-Z"),
    ];
    let mut body_dirs = Vec::new();
    for tube in &design.tubes {
        if tube.curved.unwrap_or(false) {
            continue;
        }
        let start = point_key(tube.position);
        let end = point_key(tube.far_point());
        let other = if start == here {
            Some(tube.far_point())
        } else if end == here {
            Some(tube.position)
        } else {
            None
        };
        let Some(other) = other else {
            continue;
        };
        let vector = [
            other[0] - connector.position[0],
            other[1] - connector.position[1],
            other[2] - connector.position[2],
        ];
        let length = (vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]).sqrt();
        if length > 0.0 {
            body_dirs.push([vector[0] / length, vector[1] / length, vector[2] / length]);
        }
    }
    if body_dirs.is_empty() {
        return diagonals.to_vec();
    }
    diagonals
        .into_iter()
        .filter(|(direction, _, _)| {
            body_dirs.iter().any(|body| {
                direction[0] * body[0] + direction[1] * body[1] + direction[2] * body[2] > 0.5
            })
        })
        .collect()
}

fn screen_arrows(
    camera: &Camera,
    viewport: Rect,
    design: &DesignView,
    connector: &ConnectorView,
    diagonal: bool,
) -> Option<Vec<ScreenArrow>> {
    let center = qdf_point(connector.position);
    let anchor = camera.project(center, viewport)?;
    Some(
        connector_arrow_specs(design, connector, diagonal)
            .into_iter()
            .filter_map(|(direction, _, label)| {
                let direction_scene = Vec3::new(
                    direction[0] as f32,
                    direction[1] as f32,
                    direction[2] as f32,
                )
                .normalize_or_zero();
                let start = camera.project(center + direction_scene * 0.03, viewport)?;
                let shaft_end = camera.project(center + direction_scene * 0.09, viewport)?;
                let tip = camera.project(center + direction_scene * 0.12, viewport)?;
                Some(ScreenArrow {
                    direction,
                    anchor,
                    shaft: [start, shaft_end],
                    tip,
                    label,
                })
            })
            .collect(),
    )
}

struct GizmoTextures {
    positive_sources: [egui::ColorImage; 3],
    negative_sources: [egui::ColorImage; 3],
    positive: [egui::TextureHandle; 3],
    negative: [egui::TextureHandle; 3],
    positive_keys: [[i32; 4]; 3],
    negative_keys: [[i32; 4]; 3],
}

impl GizmoTextures {
    fn load(ctx: &egui::Context) -> Option<Self> {
        let labels = ["X", "Y", "Z"];
        let mut positive_sources = Vec::with_capacity(3);
        let mut negative_sources = Vec::with_capacity(3);
        let mut positive = Vec::with_capacity(3);
        let mut negative = Vec::with_capacity(3);
        for (index, label) in labels.into_iter().enumerate() {
            let color = AXIS_COLORS[index];
            let positive_source = canvas_gizmo_head_image(color, Some(label))?;
            let negative_source = canvas_gizmo_head_image(color, None)?;
            positive_sources.push(positive_source.clone());
            negative_sources.push(negative_source.clone());
            positive.push(ctx.load_texture(
                format!("quadro-axis-{label}"),
                positive_source,
                egui::TextureOptions::NEAREST,
            ));
            negative.push(ctx.load_texture(
                format!("quadro-axis-negative-{label}"),
                negative_source,
                egui::TextureOptions::NEAREST,
            ));
        }
        Some(Self {
            positive_sources: positive_sources.try_into().ok()?,
            negative_sources: negative_sources.try_into().ok()?,
            positive: positive.try_into().ok()?,
            negative: negative.try_into().ok()?,
            positive_keys: [[i32::MIN; 4]; 3],
            negative_keys: [[i32::MIN; 4]; 3],
        })
    }
}

fn canvas_gizmo_head_image(color: Color32, label: Option<&str>) -> Option<egui::ColorImage> {
    const SIZE: u32 = 64;
    let document = web_sys::window()?.document()?;
    let source: web_sys::HtmlCanvasElement =
        document.create_element("canvas").ok()?.dyn_into().ok()?;
    source.set_width(SIZE);
    source.set_height(SIZE);
    let context: web_sys::CanvasRenderingContext2d =
        source.get_context("2d").ok()??.dyn_into().ok()?;
    context.set_fill_style_str(&format!("rgb({},{},{})", color.r(), color.g(), color.b()));
    context.begin_path();
    context
        .arc(32.0, 32.0, 16.0, 0.0, std::f64::consts::TAU)
        .ok()?;
    context.close_path();
    context.fill();
    if let Some(label) = label {
        context.set_font("18px Inter var, Arial, sans-serif");
        context.set_text_align("center");
        context.set_fill_style_str("white");
        let _ = context.fill_text(label, 32.0, 41.0);
    }
    let image_data = context
        .get_image_data(0.0, 0.0, SIZE as f64, SIZE as f64)
        .ok()?;
    let data = image_data.data();
    Some(egui::ColorImage::from_rgba_unmultiplied(
        [SIZE as usize, SIZE as usize],
        &data.0,
    ))
}

fn mip_chain(source: &egui::ColorImage) -> Vec<Vec<[f32; 4]>> {
    let decode = |value: u8| {
        let normalized = f32::from(value) / 255.0;
        let linear = if normalized <= 0.04045 {
            normalized / 12.92
        } else {
            ((normalized + 0.055) / 1.055).powf(2.4)
        };
        linear * 255.0
    };
    let rgba = |pixel: Color32| {
        let [red, green, blue, alpha] = pixel.to_srgba_unmultiplied();
        [decode(red), decode(green), decode(blue), f32::from(alpha)]
    };
    let mut levels: Vec<Vec<[f32; 4]>> = vec![source.pixels().iter().copied().map(rgba).collect()];
    let mut size = source.resolution()[0];
    while size > 1 {
        let Some(previous) = levels.last() else {
            break;
        };
        let next_size = (size / 2).max(1);
        let mut next = vec![[0.0; 4]; next_size * next_size];
        for y in 0..next_size {
            for x in 0..next_size {
                for dy in 0..2 {
                    for dx in 0..2 {
                        let source_x = (x * 2 + dx).min(size - 1);
                        let source_y = (y * 2 + dy).min(size - 1);
                        let sample = previous[source_y * size + source_x];
                        let target = &mut next[y * next_size + x];
                        for channel in 0..4 {
                            target[channel] += sample[channel] * 0.25;
                        }
                    }
                }
            }
        }
        levels.push(next);
        size = next_size;
    }
    levels
}

fn sample_bilinear(level: &[[f32; 4]], size: usize, u: f32, v: f32) -> [f32; 4] {
    let max = size.saturating_sub(1) as f32;
    let x = (u * size as f32 - 0.5).clamp(0.0, max);
    let y = (v * size as f32 - 0.5).clamp(0.0, max);
    let x0 = x.floor() as usize;
    let y0 = y.floor() as usize;
    let x1 = (x0 + 1).min(size - 1);
    let y1 = (y0 + 1).min(size - 1);
    let fx = x - x0 as f32;
    let fy = y - y0 as f32;
    let p00 = level[y0 * size + x0];
    let p10 = level[y0 * size + x1];
    let p01 = level[y1 * size + x0];
    let p11 = level[y1 * size + x1];
    std::array::from_fn(|channel| {
        (p00[channel] * (1.0 - fx) + p10[channel] * fx) * (1.0 - fy)
            + (p01[channel] * (1.0 - fx) + p11[channel] * fx) * fy
    })
}

fn gizmo_key(center_px: Vec2, size_px: u32) -> [i32; 4] {
    let left = (center_px.x - size_px as f32 * 0.5).floor() as i32;
    let top = (center_px.y - size_px as f32 * 0.5).floor() as i32;
    [
        left,
        top,
        (center_px.x * 256.0).round() as i32,
        (center_px.y * 256.0).round() as i32,
    ]
}

fn render_gizmo_head(
    source: &egui::ColorImage,
    center_px: Vec2,
    size_px: u32,
    lod_bias: f32,
    alpha_threshold: f32,
) -> egui::ColorImage {
    let [left, top, _, _] = gizmo_key(center_px, size_px);
    let mips = mip_chain(source);
    let lod = ((64.0 / size_px as f32).log2() + lod_bias).max(0.0);
    let low = (lod.floor() as usize).min(mips.len() - 1);
    let high = (low + 1).min(mips.len() - 1);
    let blend = lod - low as f32;
    let mut pixels = Vec::with_capacity((size_px * size_px) as usize);
    for y in 0..size_px {
        for x in 0..size_px {
            let u = (left as f32 + x as f32 + 0.5 - (center_px.x - size_px as f32 * 0.5))
                / size_px as f32;
            let v = (top as f32 + y as f32 + 0.5 - (center_px.y - size_px as f32 * 0.5))
                / size_px as f32;
            let a = sample_bilinear(&mips[low], 64 >> low, u, v);
            let b = sample_bilinear(&mips[high], 64 >> high, u, v);
            let color: [f32; 4] =
                std::array::from_fn(|channel| a[channel] * (1.0 - blend) + b[channel] * blend);
            let encode = |value: f32| {
                let linear = (value / 255.0).clamp(0.0, 1.0);
                let srgb = if linear <= 0.0031308 {
                    linear * 12.92
                } else {
                    1.055 * linear.powf(1.0 / 2.4) - 0.055
                };
                srgb * 255.0
            };
            let alpha = color[3] / 255.0;
            pixels.push(if alpha < alpha_threshold {
                Color32::TRANSPARENT
            } else {
                Color32::from_rgba_unmultiplied(
                    encode(color[0]).round().clamp(0.0, 255.0) as u8,
                    encode(color[1]).round().clamp(0.0, 255.0) as u8,
                    encode(color[2]).round().clamp(0.0, 255.0) as u8,
                    color[3].round().clamp(0.0, 255.0) as u8,
                )
            });
        }
    }
    egui::ColorImage::new([size_px as usize, size_px as usize], pixels)
}

fn paint_axes(ui: &egui::Ui, viewport: Rect, camera: Camera, textures: Option<&mut GizmoTextures>) {
    let painter = ui.painter().with_clip_rect(viewport);
    let anchor = egui::pos2(viewport.left() + 60.0, viewport.bottom() - 60.0);
    let axes = [Vec3::X, Vec3::Y, Vec3::Z];
    let labels = ["X", "Y", "Z"];
    let vectors = axes.map(|axis| {
        let vector = camera.axis_direction(axis);
        egui::vec2(vector.x, vector.y) * 40.0
    });

    for (index, vector) in vectors.into_iter().enumerate().rev() {
        let normal = egui::vec2(-vector.y, vector.x).normalized() * 1.5;
        painter.add(egui::Shape::convex_polygon(
            vec![
                anchor - normal,
                anchor + normal,
                anchor + vector + normal,
                anchor + vector - normal,
            ],
            AXIS_COLORS[index],
            Stroke::NONE,
        ));
    }
    let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    if let Some(textures) = textures {
        let pixels_per_point = ui.ctx().pixels_per_point();
        for (index, vector) in vectors.iter().copied().enumerate() {
            let center = anchor - vector - egui::vec2(0.0, 0.15);
            let center_px = Vec2::new(center.x * pixels_per_point, center.y * pixels_per_point);
            let size_px = (30.0 * pixels_per_point).round().max(1.0) as u32;
            let key = gizmo_key(center_px, size_px);
            if textures.negative_keys[index] != key {
                let image = render_gizmo_head(
                    &textures.negative_sources[index],
                    center_px,
                    size_px,
                    -0.18,
                    0.4,
                );
                textures.negative[index].set(image, egui::TextureOptions::NEAREST);
                textures.negative_keys[index] = key;
            }
            painter.image(
                textures.negative[index].id(),
                egui::Rect::from_min_size(
                    egui::pos2(
                        key[0] as f32 / pixels_per_point,
                        key[1] as f32 / pixels_per_point,
                    ),
                    egui::vec2(
                        size_px as f32 / pixels_per_point,
                        size_px as f32 / pixels_per_point,
                    ),
                ),
                uv,
                Color32::from_white_alpha(191),
            );
        }
        for (index, vector) in vectors.iter().copied().enumerate() {
            let center = anchor + vector - egui::vec2(0.0, 0.15);
            let center_px = Vec2::new(center.x * pixels_per_point, center.y * pixels_per_point);
            let size_px = (40.0 * pixels_per_point).round().max(1.0) as u32;
            let key = gizmo_key(center_px, size_px);
            if textures.positive_keys[index] != key {
                let image = render_gizmo_head(
                    &textures.positive_sources[index],
                    center_px,
                    size_px,
                    0.12,
                    0.3,
                );
                textures.positive[index].set(image, egui::TextureOptions::NEAREST);
                textures.positive_keys[index] = key;
            }
            painter.image(
                textures.positive[index].id(),
                egui::Rect::from_min_size(
                    egui::pos2(
                        key[0] as f32 / pixels_per_point,
                        key[1] as f32 / pixels_per_point,
                    ),
                    egui::vec2(
                        size_px as f32 / pixels_per_point,
                        size_px as f32 / pixels_per_point,
                    ),
                ),
                uv,
                Color32::WHITE,
            );
        }
    } else {
        for index in 0..3 {
            let negative = anchor - vectors[index];
            let color = AXIS_COLORS[index];
            painter.circle_filled(
                negative,
                7.5,
                Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 191),
            );
        }
        for (index, vector) in vectors.into_iter().enumerate() {
            let positive = anchor + vector;
            let color = AXIS_COLORS[index];
            painter.circle_filled(positive, 10.0, color);
            painter.text(
                positive + egui::vec2(0.0, 1.0),
                egui::Align2::CENTER_CENTER,
                labels[index],
                egui::FontId::new(11.25, egui::FontFamily::Name("Quadro Bold".into())),
                Color32::WHITE,
            );
        }
    }
}

fn zoom_button(ui: &egui::Ui, rect: Rect, label: &str, id: &str) -> egui::Response {
    let response = ui.interact(rect, ui.scope_id().with(id), Sense::click());
    let fill = if response.hovered() {
        Color32::from_rgb(55, 65, 81)
    } else {
        Color32::from_rgb(70, 79, 92)
    };
    ui.painter().rect_filled(rect, 8.0, fill);
    ui.painter().text(
        rect.center() + egui::vec2(0.0, -2.5),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::new(20.0, egui::FontFamily::Proportional),
        Color32::WHITE,
    );
    response
}

fn tube_distance(ray: Ray, tube: &TubeView) -> Option<f32> {
    if tube.curved.unwrap_or(false) && tube.curve_end.is_some() {
        let points = curved_points(tube);
        return points
            .windows(2)
            .filter_map(|segment| ray_segment_distance(ray, segment[0], segment[1], 0.025))
            .min_by(f32::total_cmp);
    }
    let a = qdf_point(tube.position);
    let b = qdf_point(tube.far_point());
    ray_segment_distance(ray, a, b, 0.025)
}

fn curved_points(tube: &TubeView) -> Vec<Vec3> {
    let Some(curve_end) = tube.curve_end else {
        return vec![qdf_point(tube.position), qdf_point(tube.far_point())];
    };
    let magnitude = (tube.direction[0] * tube.direction[0]
        + tube.direction[1] * tube.direction[1]
        + tube.direction[2] * tube.direction[2])
        .sqrt();
    if magnitude == 0.0 {
        return Vec::new();
    }
    let start_dir = Vec3::new(
        (tube.direction[0] / magnitude) as f32,
        (tube.direction[1] / magnitude) as f32,
        (tube.direction[2] / magnitude) as f32,
    );
    let end_dir = Vec3::new(
        curve_end[0] as f32,
        curve_end[1] as f32,
        curve_end[2] as f32,
    );
    let radius = (tube.length + 5.0) as f32 * 10.0 * QDF_SCALE as f32;
    let center = qdf_point(tube.position) + end_dir * radius;
    (0..=12)
        .map(|index| {
            let angle = index as f32 / 12.0 * std::f32::consts::FRAC_PI_2;
            center - end_dir * (radius * angle.cos()) + start_dir * (radius * angle.sin())
        })
        .collect()
}

fn panel_pick_distance(ray: Ray, panel: &crate::model::PanelView) -> Option<f32> {
    let corners = panel.corners.map(qdf_point);
    let edge_u = corners[1] - corners[0];
    let edge_v = corners[3] - corners[0];
    let normal = edge_u.cross(edge_v);
    let denominator = normal.dot(ray.direction);
    if denominator.abs() < 1e-7 {
        return None;
    }
    let distance = normal.dot(corners[0] - ray.origin) / denominator;
    if distance < 0.0 {
        return None;
    }
    let offset = ray.origin + ray.direction * distance - corners[0];
    let u = offset.dot(edge_u) / edge_u.length_squared().max(1e-7);
    let v = offset.dot(edge_v) / edge_v.length_squared().max(1e-7);
    ((0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v)).then_some(distance)
}

fn ray_segment_distance(ray: Ray, a: Vec3, b: Vec3, radius: f32) -> Option<f32> {
    let u = ray.direction;
    let v = b - a;
    let w = ray.origin - a;
    let a_dot = u.dot(u);
    let b_dot = u.dot(v);
    let c_dot = v.dot(v);
    let d_dot = u.dot(w);
    let e_dot = v.dot(w);
    let denominator = a_dot * c_dot - b_dot * b_dot;
    let (ray_t, segment_t) = if denominator.abs() < 1e-7 {
        (e_dot / c_dot.max(1e-7), 0.0)
    } else {
        let ray_t = (b_dot * e_dot - c_dot * d_dot) / denominator;
        let segment_t = (a_dot * e_dot - b_dot * d_dot) / denominator;
        (ray_t, segment_t.clamp(0.0, 1.0))
    };
    let closest = a + v * segment_t;
    let distance = (ray.origin + u * ray_t - closest).length();
    (distance <= radius + 0.015).then_some(ray_t.max(0.0))
}

fn ray_sphere(ray: Ray, center: Vec3, radius: f32) -> Option<f32> {
    let offset = ray.origin - center;
    let b = offset.dot(ray.direction);
    let c = offset.dot(offset) - radius * radius;
    let discriminant = b * b - c;
    if discriminant < 0.0 {
        return None;
    }
    let t = -b - discriminant.sqrt();
    (t >= 0.0).then_some(t)
}

pub fn pick_object(design: &DesignView, ray: Ray) -> Option<String> {
    let mut best: Option<(f32, String)> = None;
    let mut consider = |distance: Option<f32>, id: &str| {
        if let Some(distance) = distance
            && best.as_ref().is_none_or(|(current, _)| distance < *current)
        {
            best = Some((distance, id.to_owned()));
        }
    };
    for tube in &design.tubes {
        if tube.visible {
            consider(tube_distance(ray, tube), &tube.id);
        }
    }
    for connector in &design.connectors {
        if connector.visible {
            consider(
                ray_sphere(ray, qdf_point(connector.position), 0.035),
                &connector.id,
            );
        }
    }
    for corner in &design.corners {
        let distance = ray_segment_distance(
            ray,
            qdf_point(corner.joint_pos),
            qdf_point(corner.socket_pos),
            0.025,
        );
        consider(distance, &corner.id);
    }
    for panel in &design.panels {
        consider(panel_pick_distance(ray, panel), &panel.id);
    }
    for slide in &design.slides {
        consider(slide_pick_distance(design, slide, ray), &slide.id);
    }
    for bridge in &design.bridges {
        consider(bridge_pick_distance(design, bridge, ray), &bridge.id);
    }
    best.map(|(_, id)| id)
}

fn slide_pick_distance(design: &DesignView, slide: &SlideView, ray: Ray) -> Option<f32> {
    let top = design
        .tubes
        .iter()
        .find(|tube| tube.id == slide.top_tube_id)?;
    let handle = design
        .tubes
        .iter()
        .find(|tube| tube.id == slide.handle_tube_id)?;
    let top_start = qdf_point(top.position);
    let top_end = qdf_point(top.far_point());
    let width = top_end - top_start;
    let width_length = width.length();
    if width_length < f32::EPSILON {
        return None;
    }
    let width_dir = width / width_length;
    let top_center = (top_start + top_end) * 0.5;
    let handle_start = qdf_point(handle.position);
    let handle_end = qdf_point(handle.far_point());
    let handle_top = if handle_start.y > handle_end.y {
        handle_start
    } else {
        handle_end
    };
    let mut slide_dir = width_dir.cross(Vec3::Y).normalize_or_zero();
    if (handle_top - top_center).dot(slide_dir) > 0.0 {
        slide_dir = -slide_dir;
    }
    if slide.flip.unwrap_or(false) {
        slide_dir = -slide_dir;
    }
    let mut points = Vec::with_capacity(41);
    for index in 0..=40 {
        let t = index as f32 / 40.0;
        let height = if t < 0.15 {
            0.6 * (1.0 - 2.0 * t * t / 0.15)
        } else if t > 0.85 {
            0.6 * 0.02 * (1.0 - t) / 0.15
        } else {
            0.6 * 0.7 * (1.0 - (t - 0.15) / 0.7).powi(2) + 0.6 * 0.02
        }
        .max(0.0);
        let mut point = top_center + slide_dir * (1.3 * t);
        point.y = height;
        points.push(point);
    }
    if let Some(point) = points.last_mut() {
        point.y = 0.0;
    }
    for (index, point) in points.iter_mut().enumerate().skip(37) {
        let blend = (index - 37) as f32 / 3.0;
        point.y *= 1.0 - blend * blend;
    }
    points
        .windows(2)
        .filter_map(|segment| ray_segment_distance(ray, segment[0], segment[1], 0.055))
        .min_by(f32::total_cmp)
}

fn bridge_pick_distance(
    design: &DesignView,
    bridge: &crate::model::BridgeView,
    ray: Ray,
) -> Option<f32> {
    let tube_a = design
        .tubes
        .iter()
        .find(|tube| tube.id == bridge.tube_a_id)?;
    let tube_b = design
        .tubes
        .iter()
        .find(|tube| tube.id == bridge.tube_b_id)?;
    let a1 = qdf_point(tube_a.position);
    let a2 = qdf_point(tube_a.far_point());
    let b1_raw = qdf_point(tube_b.position);
    let b2_raw = qdf_point(tube_b.far_point());
    let (b1, b2) = if a1.distance(b1_raw) <= a1.distance(b2_raw) {
        (b1_raw, b2_raw)
    } else {
        (b2_raw, b1_raw)
    };
    let along = a2 - a1;
    let length = along.length();
    if length < f32::EPSILON {
        return None;
    }
    let along_dir = along / length;
    let mid_a = (a1 + a2) * 0.5;
    let mid_b = (b1 + b2) * 0.5;
    let gap = mid_b - mid_a;
    let half = along_dir * length * 0.5;
    (0..9)
        .filter_map(|index| {
            let t = (index as f32 + 0.5) / 9.0;
            let mut center = mid_a + gap * t;
            center.y -= 0.12 * 4.0 * t * (1.0 - t);
            ray_segment_distance(ray, center - half, center + half, 0.035)
        })
        .min_by(f32::total_cmp)
}

fn project_bounds(points: &[Vec3], camera: &Camera, viewport: Rect) -> Option<Rect> {
    let mut minimum = Pos2::new(f32::INFINITY, f32::INFINITY);
    let mut maximum = Pos2::new(f32::NEG_INFINITY, f32::NEG_INFINITY);
    let mut any = false;
    for point in points {
        if let Some(projected) = camera.project(*point, viewport) {
            minimum.x = minimum.x.min(projected.x);
            minimum.y = minimum.y.min(projected.y);
            maximum.x = maximum.x.max(projected.x);
            maximum.y = maximum.y.max(projected.y);
            any = true;
        }
    }
    any.then_some(Rect::from_two_pos(minimum, maximum))
}

fn select_in_rect(
    design: &DesignView,
    camera: &Camera,
    selection: Rect,
    viewport: Rect,
) -> Vec<String> {
    let mut selected = Vec::new();
    for tube in &design.tubes {
        let points = if tube.curved.unwrap_or(false) && tube.curve_end.is_some() {
            curved_points(tube)
                .into_iter()
                .enumerate()
                .filter(|(index, _)| matches!(index % 3, 0) || *index == 12)
                .map(|(_, point)| point)
                .collect::<Vec<_>>()
        } else {
            vec![
                qdf_point(tube.position),
                qdf_point(tube.far_point()),
                (qdf_point(tube.position) + qdf_point(tube.far_point())) * 0.5,
            ]
        };
        if project_bounds(&points, camera, viewport)
            .is_some_and(|bounds| bounds.intersects(selection))
        {
            selected.push(tube.id.clone());
        }
    }
    for connector in &design.connectors {
        if let Some(point) = camera.project(qdf_point(connector.position), viewport)
            && selection.contains(point)
        {
            selected.push(connector.id.clone());
        }
    }
    for panel in &design.panels {
        let points = panel.corners.map(qdf_point).to_vec();
        if project_bounds(&points, camera, viewport)
            .is_some_and(|bounds| bounds.intersects(selection))
        {
            selected.push(panel.id.clone());
        }
    }
    for slide in &design.slides {
        let mut points = Vec::new();
        for tube_id in [&slide.top_tube_id, &slide.handle_tube_id] {
            if let Some(tube) = design.tubes.iter().find(|tube| tube.id == *tube_id) {
                let start = qdf_point(tube.position);
                let end = qdf_point(tube.far_point());
                points.extend([start, end, (start + end) * 0.5]);
            }
        }
        if project_bounds(&points, camera, viewport)
            .is_some_and(|bounds| bounds.intersects(selection))
        {
            selected.push(slide.id.clone());
        }
    }
    for corner in &design.corners {
        let points = vec![qdf_point(corner.joint_pos), qdf_point(corner.socket_pos)];
        if project_bounds(&points, camera, viewport)
            .is_some_and(|bounds| bounds.intersects(selection))
        {
            selected.push(corner.id.clone());
        }
    }
    for bridge in &design.bridges {
        let mut points = Vec::new();
        for tube_id in [&bridge.tube_a_id, &bridge.tube_b_id] {
            if let Some(tube) = design.tubes.iter().find(|tube| tube.id == *tube_id) {
                let start = qdf_point(tube.position);
                let end = qdf_point(tube.far_point());
                points.extend([start, end, (start + end) * 0.5]);
            }
        }
        if project_bounds(&points, camera, viewport)
            .is_some_and(|bounds| bounds.intersects(selection))
        {
            selected.push(bridge.id.clone());
        }
    }
    selected
}

pub fn init(state: &egui_wgpu::RenderState) {
    let device = &state.device;
    let module = device.create_shader_module(wgpu::include_wgsl!("viewport.wgsl"));
    let camera_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("quadro camera layout"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("quadro viewport pipeline layout"),
        bind_group_layouts: &[Some(&camera_layout)],
        immediate_size: 0,
    });
    let depth = wgpu::DepthStencilState {
        format: wgpu::TextureFormat::Depth24Plus,
        depth_write_enabled: Some(true),
        depth_compare: Some(wgpu::CompareFunction::LessEqual),
        stencil: Default::default(),
        bias: Default::default(),
    };
    let solid_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("quadro solid pipeline"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vertex"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Vertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![
                    0 => Float32x3,
                    1 => Float32x3,
                    2 => Float32x3,
                    3 => Float32x2,
                    4 => Float32x3
                ],
            })],
        },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fragment"),
            compilation_options: Default::default(),
            targets: &[Some(state.target_format.into())],
        }),
        primitive: wgpu::PrimitiveState {
            cull_mode: Some(wgpu::Face::Back),
            ..Default::default()
        },
        depth_stencil: Some(depth.clone()),
        multisample: wgpu::MultisampleState {
            count: MSAA_SAMPLES,
            ..Default::default()
        },
        multiview_mask: None,
        cache: None,
    });
    let line_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("quadro grid pipeline"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("grid_vertex"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Vertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3],
            })],
        },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("grid_fragment"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: state.target_format,
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            ..Default::default()
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            depth_write_enabled: Some(false),
            ..depth.clone()
        }),
        multisample: wgpu::MultisampleState {
            count: MSAA_SAMPLES,
            ..Default::default()
        },
        multiview_mask: None,
        cache: None,
    });
    let present_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("quadro present shader"),
        source: wgpu::ShaderSource::Wgsl(PRESENT_WGSL.into()),
    });
    let present_bind_group_layout =
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("quadro present layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
    let present_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("quadro present pipeline layout"),
        bind_group_layouts: &[Some(&present_bind_group_layout)],
        immediate_size: 0,
    });
    let present_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("quadro present pipeline"),
        layout: Some(&present_pipeline_layout),
        vertex: wgpu::VertexState {
            module: &present_module,
            entry_point: Some("present_vertex"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        fragment: Some(wgpu::FragmentState {
            module: &present_module,
            entry_point: Some("present_fragment"),
            compilation_options: Default::default(),
            targets: &[Some(state.target_format.into())],
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::Always),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    });
    let present_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("quadro present sampler"),
        mag_filter: wgpu::FilterMode::Nearest,
        min_filter: wgpu::FilterMode::Nearest,
        ..Default::default()
    });
    let camera_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("quadro camera"),
        size: std::mem::size_of::<CameraUniform>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let camera_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("quadro camera bind group"),
        layout: &camera_layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: camera_buffer.as_entire_binding(),
        }],
    });
    let grid = grid_vertices();
    let grid_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("quadro grid"),
        contents: bytemuck::cast_slice(&grid),
        usage: wgpu::BufferUsages::VERTEX,
    });

    state.renderer.write().callback_resources.insert(Gpu {
        solid_pipeline,
        line_pipeline,
        present_pipeline,
        present_bind_group_layout,
        present_sampler,
        target_format: state.target_format,
        camera_buffer,
        camera_bind,
        grid: grid_buffer,
        grid_vertex_count: grid.len() as u32,
        scene: None,
        offscreen: None,
    });
}

struct Gpu {
    solid_pipeline: wgpu::RenderPipeline,
    line_pipeline: wgpu::RenderPipeline,
    present_pipeline: wgpu::RenderPipeline,
    present_bind_group_layout: wgpu::BindGroupLayout,
    present_sampler: wgpu::Sampler,
    target_format: wgpu::TextureFormat,
    camera_buffer: wgpu::Buffer,
    camera_bind: wgpu::BindGroup,
    grid: wgpu::Buffer,
    grid_vertex_count: u32,
    scene: Option<(u64, wgpu::Buffer)>,
    offscreen: Option<MsaaTarget>,
}

struct MsaaTarget {
    size: [u32; 2],
    msaa_color_view: wgpu::TextureView,
    resolve_color_view: wgpu::TextureView,
    depth_view: wgpu::TextureView,
    present_bind: wgpu::BindGroup,
}

fn create_msaa_target(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
    format: wgpu::TextureFormat,
    size: [u32; 2],
) -> MsaaTarget {
    let extent = wgpu::Extent3d {
        width: size[0],
        height: size[1],
        depth_or_array_layers: 1,
    };
    let msaa_color = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("quadro msaa scene"),
        size: extent,
        mip_level_count: 1,
        sample_count: MSAA_SAMPLES,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let resolve_color = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("quadro resolved scene"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let depth = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("quadro msaa depth"),
        size: extent,
        mip_level_count: 1,
        sample_count: MSAA_SAMPLES,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth24Plus,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let msaa_color_view = msaa_color.create_view(&Default::default());
    let resolve_color_view = resolve_color.create_view(&Default::default());
    let depth_view = depth.create_view(&Default::default());
    let present_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("quadro present bind group"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&resolve_color_view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    });
    MsaaTarget {
        size,
        msaa_color_view,
        resolve_color_view,
        depth_view,
        present_bind,
    }
}

struct Paint {
    matrix: Mat4,
    grid_origin: [f32; 4],
    camera_pos: [f32; 4],
    viewport_pixels: [u32; 2],
    revision: u64,
    vertices: Arc<Vec<Vertex>>,
}

impl egui_wgpu::CallbackTrait for Paint {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _: &egui_wgpu::ScreenDescriptor,
        encoder: &mut wgpu::CommandEncoder,
        resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        if let Some(gpu) = resources.get_mut::<Gpu>() {
            queue.write_buffer(
                &gpu.camera_buffer,
                0,
                bytemuck::bytes_of(&CameraUniform {
                    matrix: self.matrix.to_cols_array_2d(),
                    grid_origin: self.grid_origin,
                    camera_pos: self.camera_pos,
                }),
            );
            let needs_upload = gpu
                .scene
                .as_ref()
                .is_none_or(|(revision, _)| *revision != self.revision);
            if needs_upload && !self.vertices.is_empty() {
                let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("quadro scene vertices"),
                    contents: bytemuck::cast_slice(&self.vertices),
                    usage: wgpu::BufferUsages::VERTEX,
                });
                gpu.scene = Some((self.revision, buffer));
            }

            if gpu
                .offscreen
                .as_ref()
                .is_none_or(|target| target.size != self.viewport_pixels)
            {
                let target = create_msaa_target(
                    device,
                    &gpu.present_bind_group_layout,
                    &gpu.present_sampler,
                    gpu.target_format,
                    self.viewport_pixels,
                );
                gpu.offscreen = Some(target);
            }
            let Some(target) = gpu.offscreen.as_ref() else {
                return Vec::new();
            };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("quadro msaa scene pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target.msaa_color_view,
                    depth_slice: None,
                    resolve_target: Some(&target.resolve_color_view),
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 232.0 / 255.0,
                            g: 232.0 / 255.0,
                            b: 236.0 / 255.0,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &target.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_viewport(
                0.0,
                0.0,
                target.size[0] as f32,
                target.size[1] as f32,
                0.0,
                1.0,
            );
            pass.set_bind_group(0, &gpu.camera_bind, &[]);
            if let Some((_, scene)) = &gpu.scene {
                pass.set_pipeline(&gpu.solid_pipeline);
                pass.set_vertex_buffer(0, scene.slice(..));
                pass.draw(0..self.vertices.len() as u32, 0..1);
            }
            pass.set_pipeline(&gpu.line_pipeline);
            pass.set_vertex_buffer(0, gpu.grid.slice(..));
            pass.draw(0..gpu.grid_vertex_count, 0..1);
        }
        Vec::new()
    }

    fn paint(
        &self,
        info: egui::PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        resources: &egui_wgpu::CallbackResources,
    ) {
        let Some(gpu) = resources.get::<Gpu>() else {
            return;
        };
        let viewport = info.viewport_in_pixels();
        pass.set_viewport(
            viewport.left_px as f32,
            viewport.top_px as f32,
            viewport.width_px as f32,
            viewport.height_px as f32,
            0.0,
            1.0,
        );
        let Some(target) = &gpu.offscreen else {
            return;
        };
        pass.set_pipeline(&gpu.present_pipeline);
        pass.set_bind_group(0, &target.present_bind, &[]);
        pass.draw(0..3, 0..1);
    }
}
