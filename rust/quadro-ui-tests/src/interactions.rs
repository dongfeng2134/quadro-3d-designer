use std::sync::Arc;

use anyhow::{Result, ensure};
use ferridriver::{Page, options::MouseButton};
use serde_json::{Value, json};

use crate::{
    common::{
        Engine, PageOptions, Point, Rect, click_control, mouse_drag, open_session, push_actions,
        state, wait_until,
    },
    math::project_qdf,
};

fn design() -> Value {
    json!({
        "design": {
            "tubes": [
                {"id":"t_a","colorId":4,"color":"blue","position":[-300,0,-300],"direction":[4,0,0,0],"length":35,"visible":true},
                {"id":"t_b","colorId":2,"color":"red","position":[300,300,300],"direction":[0,0,4,0],"length":35,"visible":true}
            ],
            "connectors": [
                {"id":"c_a1","type":1,"position":[-300,0,-300],"direction":[4,0,0,0],"visible":true,"bitmask":4095,"id1":0,"id2":0},
                {"id":"c_a2","type":1,"position":[100,0,-300],"direction":[4,0,0,0],"visible":true,"bitmask":4095,"id1":0,"id2":0},
                {"id":"c_b1","type":1,"position":[300,300,300],"direction":[4,0,0,0],"visible":true,"bitmask":4095,"id1":0,"id2":0},
                {"id":"c_b2","type":1,"position":[300,300,700],"direction":[4,0,0,0],"visible":true,"bitmask":4095,"id1":0,"id2":0}
            ],
            "panels":[],"slides":[],"corners":[],"bridges":[]
        },
        "selectedColor": "random",
        "selectedLength": 35
    })
}

fn state_viewport(state: &Value) -> Rect {
    serde_json::from_value(state["controls"]["viewport"].clone()).expect("viewport rect")
}

fn normalized(from: Point, to: Point) -> Point {
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    let length = (dx * dx + dy * dy).sqrt();
    Point {
        x: dx / length,
        y: dy / length,
    }
}

fn positions(state: &Value) -> Vec<(String, Value)> {
    state["design"]["tubes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tube| {
            (
                tube["id"].as_str().unwrap().to_owned(),
                tube["position"].clone(),
            )
        })
        .collect()
}

async fn reload_state(page: &Arc<Page>, saved: &Value) -> Result<()> {
    page.eval_with::<()>(
        "(value) => {
          localStorage.setItem('quadro-lang', 'en');
          localStorage.setItem('quadro-autosave', JSON.stringify(value));
        }",
        saved,
    )
    .await?;
    page.reload().await?;
    wait_until(page, 30_000, |state| {
        state.pointer("/controls/viewport").is_some()
    })
    .await?;
    Ok(())
}

async fn click_css(page: &Arc<Page>, point: Point) -> Result<()> {
    page.mouse().click(point.x, point.y).await?;
    page.wait_for_timeout(160).await;
    Ok(())
}

pub async fn run(url: &str) -> Result<()> {
    let saved = design();
    let session = open_session(Engine::Chromium, url, PageOptions::default(), Some(&saved)).await?;
    let page = &session.page;
    let mut current = state(page).await?;
    let viewport = state_viewport(&current);
    let before = positions(&current);

    let from = Point {
        x: viewport.left + 8.0,
        y: viewport.top + 8.0,
    };
    let to = Point {
        x: viewport.right - 8.0,
        y: viewport.bottom - 8.0,
    };
    mouse_drag(page, from, to, MouseButton::Left, 6).await?;
    current = state(page).await?;
    ensure!(current["selectedIds"].as_array().map(Vec::len) == Some(6));

    let center_qdf = [0.0, 150.0, 200.0];
    let center = project_qdf(&viewport, center_qdf);
    let axis = normalized(
        center,
        project_qdf(
            &viewport,
            [center_qdf[0], center_qdf[1] + 450.0, center_qdf[2]],
        ),
    );
    let start = Point {
        x: center.x + axis.x * 24.0,
        y: center.y + axis.y * 24.0,
    };
    let end = Point {
        x: center.x + axis.x * 64.0,
        y: center.y + axis.y * 64.0,
    };
    await_click_only(page, start).await?;
    ensure!(state(page).await?["history"] == json!({"past":0,"future":0}));

    mouse_drag(page, start, end, MouseButton::Left, 6).await?;
    current = state(page).await?;
    let moved = positions(&current);
    let delta_y = moved[0].1[1].as_f64().unwrap() - before[0].1[1].as_f64().unwrap();
    ensure!(delta_y != 0.0);
    ensure!(delta_y % 100.0 == 0.0);
    ensure!(current["history"] == json!({"past":1,"future":0}));
    click_control(page, "undo").await?;
    ensure!(positions(&state(page).await?) == before);
    click_control(page, "redo").await?;
    ensure!(positions(&state(page).await?) == moved);

    let moved_center_qdf = [center_qdf[0], center_qdf[1] + delta_y, center_qdf[2]];
    let moved_center = project_qdf(&viewport, moved_center_qdf);
    let moved_axis = normalized(
        moved_center,
        project_qdf(
            &viewport,
            [
                moved_center_qdf[0],
                moved_center_qdf[1] + 450.0,
                moved_center_qdf[2],
            ],
        ),
    );
    page.keyboard().down("Alt").await?;
    mouse_drag(
        page,
        Point {
            x: moved_center.x + moved_axis.x * 24.0,
            y: moved_center.y + moved_axis.y * 24.0,
        },
        Point {
            x: moved_center.x + moved_axis.x * 42.0,
            y: moved_center.y + moved_axis.y * 42.0,
        },
        MouseButton::Left,
        6,
    )
    .await?;
    page.keyboard().up("Alt").await?;
    let free_moved = positions(&state(page).await?);
    let free_delta = free_moved[0].1[1].as_f64().unwrap() - moved[0].1[1].as_f64().unwrap();
    ensure!(free_delta != 0.0 && free_delta % 100.0 != 0.0);

    let screenshot_before = page.screenshot().await?;
    let rotate_start = Point {
        x: viewport.left + (viewport.right - viewport.left) * 0.72,
        y: viewport.top + (viewport.bottom - viewport.top) * 0.2,
    };
    mouse_drag(
        page,
        rotate_start,
        Point {
            x: rotate_start.x + 80.0,
            y: rotate_start.y + 50.0,
        },
        MouseButton::Right,
        6,
    )
    .await?;
    let screenshot_after = page.screenshot().await?;
    ensure!(screenshot_after != screenshot_before);
    ensure!(positions(&state(page).await?) == free_moved);
    ensure!(state(page).await?["selectedIds"].as_array().map(Vec::len) == Some(6));

    let before_zoom = page.screenshot().await?;
    click_control(page, "viewport:zoom-in").await?;
    let after_zoom = page.screenshot().await?;
    ensure!(after_zoom != before_zoom);
    ensure!(positions(&state(page).await?) == free_moved);

    let selection = session.new_page().await?;
    selection.goto(url).await?;
    reload_state(&selection, &saved).await?;
    let selection_state = state(&selection).await?;
    let selection_viewport = state_viewport(&selection_state);
    let tube_a = project_qdf(&selection_viewport, [-100.0, 0.0, -300.0]);
    let tube_b = project_qdf(&selection_viewport, [300.0, 300.0, 500.0]);
    let before_hover = selection.screenshot().await?;
    selection.mouse().r#move(tube_a.x, tube_a.y).await?;
    wait_until(&selection, 4000, |state| state["hoveredId"] == "t_a").await?;
    ensure!(selection.screenshot().await? != before_hover);
    click_css(&selection, tube_a).await?;
    ensure!(state(&selection).await?["selectedIds"] == json!(["t_a"]));
    selection.keyboard().down("Shift").await?;
    click_css(&selection, tube_b).await?;
    selection.keyboard().up("Shift").await?;
    ensure!(state(&selection).await?["selectedIds"] == json!(["t_a", "t_b"]));

    let panel = json!({
        "design": {
            "tubes": [],
            "connectors": [{"id":"c_origin","type":1,"position":[0,0,0],"direction":[4,0,0,0],"visible":true,"bitmask":4095,"id1":0,"id2":0}],
            "panels": [{"id":"p_pick","corners":[[0,0,0],[400,0,0],[400,400,0],[0,400,0]],"color":"#38a169","material":"solid"}],
            "slides": [], "corners": [], "bridges": []
        },
        "selectedColor": "random",
        "selectedLength": 35
    });
    reload_state(&selection, &panel).await?;
    let panel_point = project_qdf(&selection_viewport, [200.0, 200.0, 0.0]);
    click_css(&selection, panel_point).await?;
    wait_until(&selection, 4000, |state| {
        state["selectedId"] == "p_pick" && state.pointer("/controls/panel:material:glass").is_some()
    })
    .await?;
    click_control(&selection, "panel:material:glass").await?;
    wait_until(&selection, 4000, |state| {
        state["design"]["panels"][0]["material"] == "glass"
    })
    .await?;
    let row: Point = selection
        .eval(
            "(() => {
              const app = window.__QUADRO_TEST_STATE__;
              const key = Object.keys(app.controls).find(
                key => key.startsWith('parts:panel:') && !key.startsWith('parts:panel-color:')
              );
              const rect = app.controls[key];
              const canvas = document.querySelector('canvas');
              const bounds = canvas.getBoundingClientRect();
              const scaleX = app.pixelsPerPoint * bounds.width / canvas.width;
              const scaleY = app.pixelsPerPoint * bounds.height / canvas.height;
              return {
                x: bounds.left + (rect.left + rect.right) * 0.5 * scaleX,
                y: bounds.top + (rect.top + rect.bottom) * 0.5 * scaleY,
              };
            })()",
        )
        .await?;
    click_css(&selection, row).await?;
    wait_until(&selection, 4000, |state| {
        state["highlightedIds"]
            .as_array()
            .is_some_and(|ids| ids.iter().any(|id| id == "p_pick"))
    })
    .await?;

    let mut faithfulness = saved.clone();
    faithfulness["design"]["tubes"][0]["customTube"] = json!("keep");
    reload_state(&selection, &faithfulness).await?;
    click_control(&selection, "color:green").await?;
    let persisted: Value = selection
        .eval("JSON.parse(localStorage.getItem('quadro-autosave'))")
        .await?;
    ensure!(persisted["selectedColor"] == "green");
    ensure!(persisted["design"]["tubes"][0]["customTube"] == "keep");

    let file_session = open_session(Engine::Chromium, url, PageOptions::default(), None).await?;
    let file_page = &file_session.page;
    file_page
        .eval::<()>(
            "(() => {
              window.__WRITTEN__ = ''; window.__WRITE_COUNT__ = 0;
              const handle = {
                name: 'design.json',
                async createWritable() {
                  return {
                    async write(text) { window.__WRITTEN__ = text; window.__WRITE_COUNT__ += 1; },
                    async close() {}
                  };
                },
                async getFile() { return new File([window.__WRITTEN__], 'design.json'); }
              };
              Object.defineProperty(window, 'showSaveFilePicker', { configurable: true, value: async () => handle });
              Object.defineProperty(window, 'showOpenFilePicker', { configurable: true, value: async () => [handle] });
            })()",
        )
        .await?;
    click_control(file_page, "file:new").await?;
    wait_until(file_page, 4000, |state| {
        state.pointer("/controls/file:new").is_none()
    })
    .await?;
    let count: u64 = file_page.eval("window.__WRITE_COUNT__").await?;
    ensure!(count == 1);
    let write_one = design()["design"].clone();
    let mut write_two = write_one.clone();
    write_two["tubes"].as_array_mut().unwrap().push(json!({
        "id":"t_write","colorId":2,"color":"red","position":[0,0,0],
        "direction":[4,0,0,0],"length":35,"visible":true
    }));
    push_actions(
        file_page,
        &[
            json!({"type":"COMMIT_DESIGN","design":write_one}),
            json!({"type":"COMMIT_DESIGN","design":write_two}),
        ],
    )
    .await?;
    file_page.wait_for_timeout(700).await;
    let count: u64 = file_page.eval("window.__WRITE_COUNT__").await?;
    ensure!(count == 2);
    let written: Value = file_page.eval("JSON.parse(window.__WRITTEN__)").await?;
    ensure!(written["tubes"][2]["id"] == "t_write");

    session.close().await?;
    file_session.close().await?;
    println!("Rust browser marquee/gizmo/snap/camera: PASS");
    Ok(())
}

async fn await_click_only(page: &Arc<Page>, point: Point) -> Result<()> {
    page.mouse().r#move(point.x, point.y).await?;
    page.mouse().down().await?;
    page.mouse().up().await?;
    page.wait_for_timeout(160).await;
    Ok(())
}
