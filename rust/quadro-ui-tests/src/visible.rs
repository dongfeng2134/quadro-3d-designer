use std::sync::Arc;

use anyhow::{Result, ensure};
use ferridriver::Page;
use serde_json::{Value, json};

use crate::{
    common::{
        Engine, MOBILE, PageOptions, Rect, click_control, click_control_in, open_session,
        push_actions, rich_state, state, wait_until,
    },
    math::project_qdf,
};

fn viewport(state: &Value) -> Rect {
    serde_json::from_value(state["controls"]["viewport"].clone()).expect("viewport rect")
}

async fn world_point(page: &Arc<Page>, qdf: [f64; 3]) -> Result<crate::common::Point> {
    let current = state(page).await?;
    let viewport = viewport(&current);
    Ok(project_qdf(&viewport, qdf))
}

async fn click_world(page: &Arc<Page>, qdf: [f64; 3]) -> Result<()> {
    let point = world_point(page, qdf).await?;
    page.mouse().click(point.x, point.y).await?;
    page.wait_for_timeout(180).await;
    Ok(())
}

async fn select_object(page: &Arc<Page>, id: &str, kind: &str) -> Result<Value> {
    push_actions(
        page,
        &[json!({
            "type": if kind == "selection" { "SELECT" } else { "SET_HIGHLIGHT" },
            "id": id,
            "ids": [id],
        })],
    )
    .await?;
    if kind == "selection" {
        wait_until(page, 4000, |state| state["selectedId"] == id).await
    } else {
        wait_until(page, 4000, |state| {
            state["highlightedIds"]
                .as_array()
                .is_some_and(|ids| ids.iter().any(|value| value == id))
        })
        .await
    }
}

async fn test_root(url: &str) -> Result<()> {
    let session = open_session(Engine::Chromium, url, PageOptions::default(), None).await?;
    let page = &session.page;
    for (name, color) in [
        ("red", "#e53e3e"),
        ("green", "#38a169"),
        ("blue", "#3182ce"),
        ("yellow", "#ecc94b"),
    ] {
        click_control(page, &format!("color:{name}")).await?;
        let current = state(page).await?;
        ensure!(current["selectedColor"] == name);
        ensure!(current["controls"][format!("color:{name}")].is_object());
        let _ = color;
    }
    for length in [15, 25, 35] {
        click_control(page, &format!("length:{length}")).await?;
        ensure!(state(page).await?["selectedLength"] == length);
    }
    click_control(page, "layout:language").await?;
    ensure!(state(page).await?["language"] == "zh");
    click_control(page, "layout:language").await?;
    ensure!(state(page).await?["language"] == "en");
    click_world(page, [0.0, 0.0, 0.0]).await?;
    wait_until(page, 4000, |state| state["selectedId"] == "c_origin").await?;
    click_control(page, "viewport:zoom-in").await?;
    click_control(page, "viewport:zoom-out").await?;
    click_control(page, "viewport:arrow:+X").await?;
    let added = state(page).await?;
    ensure!(added["design"]["tubes"].as_array().map(Vec::len) == Some(1));
    let endpoint = added["design"]["connectors"]
        .as_array()
        .unwrap()
        .iter()
        .find(|connector| connector["id"] != "c_origin")
        .unwrap();
    let point = [
        endpoint["position"][0].as_f64().unwrap(),
        endpoint["position"][1].as_f64().unwrap(),
        endpoint["position"][2].as_f64().unwrap(),
    ];
    click_world(page, point).await?;
    wait_until(page, 4000, |state| {
        state.pointer("/controls/connector:diagonal").is_some()
            && state.pointer("/controls/connector:curved").is_some()
    })
    .await?;
    click_control(page, "connector:diagonal").await?;
    ensure!(state(page).await?["diagonal"] == true);
    click_control(page, "connector:diagonal").await?;
    click_control(page, "connector:curved").await?;
    ensure!(state(page).await?["curved"] == true);
    click_control(page, "connector:curved").await?;
    click_control(page, "undo").await?;
    ensure!(
        state(page).await?["design"]["tubes"]
            .as_array()
            .map(Vec::len)
            == Some(0)
    );
    click_control(page, "redo").await?;
    ensure!(
        state(page).await?["design"]["tubes"]
            .as_array()
            .map(Vec::len)
            == Some(1)
    );
    let before = state(page).await?["partsCollapsed"].clone();
    click_control(page, "parts:toggle").await?;
    ensure!(state(page).await?["partsCollapsed"] != before);
    click_control(page, "parts:toggle").await?;
    click_control(page, "file:clear").await?;
    ensure!(
        state(page)
            .await?
            .pointer("/controls/dialog:clear-confirm")
            .is_some()
    );
    click_control(page, "dialog:clear-cancel").await?;
    ensure!(
        state(page).await?["design"]["tubes"]
            .as_array()
            .map(Vec::len)
            == Some(1)
    );
    click_control(page, "file:clear").await?;
    click_control(page, "dialog:clear-confirm").await?;
    ensure!(
        state(page).await?["design"]["tubes"]
            .as_array()
            .map(Vec::len)
            == Some(0)
    );
    session.close().await?;
    println!("visible root controls: PASS");
    Ok(())
}

async fn test_files(url: &str) -> Result<()> {
    let session = open_session(Engine::Chromium, url, PageOptions::default(), None).await?;
    let page = &session.page;
    page.eval::<()>(
        "(() => {
          window.__SAVE_CALLS__ = 0; window.__WRITE_COUNT__ = 0; window.__WRITTEN__ = '';
          const savedDesign = {
            tubes: [], connectors: [{id:'c_origin',type:1,position:[0,0,0],direction:[4,0,0,0],visible:true,bitmask:4095,id1:0,id2:0}],
            panels: [], slides: [], corners: [], bridges: []
          };
          const handle = {
            name: 'design.json',
            async createWritable() {
              return {
                async write(text) { window.__WRITTEN__ = text; window.__WRITE_COUNT__ += 1; },
                async close() {}
              };
            },
            async getFile() { return new File([JSON.stringify(savedDesign)], 'opened.json', {type:'application/json'}); }
          };
          Object.defineProperty(window, 'showSaveFilePicker', { configurable:true, value: async () => {
            window.__SAVE_CALLS__ += 1; return handle;
          }});
          Object.defineProperty(window, 'showOpenFilePicker', { configurable:true, value: async () => [handle] });
        })()",
    )
    .await?;
    click_control(page, "file:new").await?;
    wait_until(page, 4000, |state| {
        state.pointer("/controls/file:new").is_none()
    })
    .await?;
    ensure!(page.eval::<u64>("window.__SAVE_CALLS__").await? == 1);
    ensure!(page.eval::<u64>("window.__WRITE_COUNT__").await? == 1);
    click_world(page, [0.0, 0.0, 0.0]).await?;
    click_control(page, "viewport:arrow:+X").await?;
    page.wait_for_timeout(700).await;
    ensure!(page.eval::<u64>("window.__WRITE_COUNT__").await? >= 2);
    let written: Value = page.eval("JSON.parse(window.__WRITTEN__)").await?;
    ensure!(written["tubes"].as_array().map(Vec::len) == Some(1));
    session.close().await?;

    let session = open_session(Engine::Chromium, url, PageOptions::default(), None).await?;
    let page = &session.page;
    page.eval::<()>(
        "(() => {
          const opened = {
            tubes: [{id:'t_open',colorId:2,color:'red',position:[0,0,0],direction:[4,0,0,0],length:35,visible:true}],
            connectors: [
              {id:'c_origin',type:1,position:[0,0,0],direction:[4,0,0,0],visible:true,bitmask:4095,id1:0,id2:0},
              {id:'c_open',type:1,position:[350,0,0],direction:[4,0,0,0],visible:true,bitmask:4095,id1:0,id2:0}
            ],
            panels:[],slides:[],corners:[],bridges:[]
          };
          const handle = { name:'opened.json', async getFile() {
            return new File([JSON.stringify(opened)], 'opened.json', {type:'application/json'});
          }};
          Object.defineProperty(window, 'showOpenFilePicker', { configurable:true, value: async () => [handle] });
        })()",
    )
    .await?;
    click_control(page, "file:open").await?;
    wait_until(page, 5000, |state| {
        state["design"]["tubes"].as_array().map(Vec::len) == Some(1)
    })
    .await?;
    wait_until(page, 5000, |state| {
        state["toast"].as_str().is_some_and(|toast| {
            toast.contains("Auto-saving to") || toast.contains("auto-saving to")
        })
    })
    .await?;
    session.close().await?;
    println!("visible file controls: PASS");
    Ok(())
}

async fn test_tube_and_panel_controls(url: &str) -> Result<()> {
    let curved = json!({
        "design": {
            "tubes": [{
                "id":"t_curve","colorId":2,"color":"red","position":[0,0,0],
                "direction":[4,0,0,0],"length":35,"visible":true,
                "curved":true,"curveEnd":[0,0,1]
            }],
            "connectors":[],"panels":[],"slides":[],"corners":[],"bridges":[]
        },
        "selectedColor":"random","selectedLength":35
    });
    let session =
        open_session(Engine::Chromium, url, PageOptions::default(), Some(&curved)).await?;
    let page = &session.page;
    select_object(page, "t_curve", "selection").await?;
    if state(page)
        .await?
        .pointer("/controls/tube:color:blue")
        .is_none()
    {
        click_world(page, [-30.0, 0.0, 200.0]).await?;
    }
    ensure!(
        state(page)
            .await?
            .pointer("/controls/tube:color:blue")
            .is_some()
    );
    for color in ["red", "green", "blue", "yellow"] {
        click_control(page, &format!("tube:color:{color}")).await?;
        ensure!(state(page).await?["design"]["tubes"][0]["color"] == color);
    }
    click_control(page, "tube:rotate-left").await?;
    let left = state(page).await?["design"]["tubes"][0]["curveEnd"].clone();
    click_control(page, "tube:rotate-right").await?;
    ensure!(state(page).await?["design"]["tubes"][0]["curveEnd"] != left);
    click_control(page, "tube:add-panel").await?;
    ensure!(state(page).await?["panelFirstTube"] == "t_curve");
    click_control(page, "tube:add-slide").await?;
    ensure!(state(page).await?["slideFirstTube"] == "t_curve");
    click_control(page, "tube:add-bridge").await?;
    ensure!(state(page).await?["bridgeFirstTube"] == "t_curve");
    click_control(page, "tube:delete").await?;
    ensure!(
        state(page).await?["design"]["tubes"]
            .as_array()
            .map(Vec::len)
            == Some(0)
    );
    session.close().await?;

    let rich = rich_state();
    let session = open_session(Engine::Chromium, url, PageOptions::default(), Some(&rich)).await?;
    let page = &session.page;
    click_world(page, [200.0, 200.0, 0.0]).await?;
    wait_until(page, 4000, |state| {
        state["selectedId"] == "p_rainbow"
            && state.pointer("/controls/panel:material:glass").is_some()
    })
    .await?;
    for color in ["red", "green", "blue", "yellow"] {
        click_control(page, &format!("panel:color:{color}")).await?;
    }
    for material in [
        "solid",
        "glass",
        "net",
        "climb",
        "mirror",
        "rainbow",
        "trampoline",
    ] {
        click_control(page, &format!("panel:material:{material}")).await?;
        ensure!(state(page).await?["design"]["panels"][0]["material"] == material);
    }
    click_control(page, "panel:material:rainbow").await?;
    wait_until(page, 4000, |state| {
        state.pointer("/controls/panel:rainbow-direction").is_some()
    })
    .await?;
    click_control(page, "panel:rainbow-direction").await?;
    let vertical = state(page).await?["design"]["panels"][0]["rainbowVertical"].clone();
    click_control(page, "panel:flip").await?;
    ensure!(state(page).await?["design"]["panels"][0]["normalFlip"] == true);
    ensure!(vertical == true);

    select_object(page, "sl_demo", "selection").await?;
    ensure!(
        state(page)
            .await?
            .pointer("/controls/slide:color:red")
            .is_some()
    );
    for color in ["red", "green", "blue", "yellow"] {
        click_control(page, &format!("slide:color:{color}")).await?;
    }
    click_control(page, "slide:flip").await?;
    ensure!(state(page).await?["design"]["slides"][0]["flip"] == true);

    select_object(page, "br_demo", "selection").await?;
    for color in ["red", "green", "blue", "yellow"] {
        click_control(page, &format!("bridge:color:{color}")).await?;
    }

    select_object(page, "k_demo", "selection").await?;
    click_control(page, "corner:flip").await?;
    click_control(page, "corner:delete").await?;
    ensure!(
        state(page).await?["design"]["corners"]
            .as_array()
            .map(Vec::len)
            == Some(0)
    );
    session.close().await?;
    println!("visible tube/corner/slide/bridge/panel controls: PASS");
    Ok(())
}

async fn test_parts_and_mobile(url: &str) -> Result<()> {
    let rich = rich_state();
    let session = open_session(Engine::Chromium, url, PageOptions::default(), Some(&rich)).await?;
    let page = &session.page;
    let panel_key: String = page
        .eval(
            "Object.keys(window.__QUADRO_TEST_STATE__.controls).find(
              key => key.startsWith('parts:panel:') && !key.startsWith('parts:panel-color:')
            )",
        )
        .await?;
    click_control_in(page, &panel_key, "parts").await?;
    ensure!(
        state(page).await?["highlightedIds"]
            .as_array()
            .is_some_and(|ids| ids.iter().any(|id| id == "p_rainbow"))
    );
    click_control_in(page, "parts:corner", "parts").await?;
    ensure!(
        state(page).await?["highlightedIds"]
            .as_array()
            .is_some_and(|ids| ids.iter().any(|id| id == "k_demo"))
    );
    session.close().await?;

    let session = open_session(
        Engine::Chromium,
        url,
        PageOptions {
            viewport: MOBILE,
            ..PageOptions::default()
        },
        None,
    )
    .await?;
    let page = &session.page;
    click_control_in(page, "color:green", "toolbar").await?;
    click_control_in(page, "length:15", "toolbar").await?;
    ensure!(state(page).await?["selectedColor"] == "green");
    ensure!(state(page).await?["selectedLength"] == 15);
    click_control_in(page, "file:new", "toolbar").await?;
    let collapsed = state(page).await?["partsCollapsed"].clone();
    click_control_in(page, "parts:toggle", "parts").await?;
    ensure!(state(page).await?["partsCollapsed"] != collapsed);
    session.close().await?;
    println!("visible parts/mobile controls: PASS");
    Ok(())
}

async fn test_dpr_and_duplicate_ids(url: &str) -> Result<()> {
    for dpr in [1.25, 1.5, 2.0] {
        let session = open_session(
            Engine::Chromium,
            url,
            PageOptions {
                dpr,
                ..PageOptions::default()
            },
            None,
        )
        .await?;
        click_control(&session.page, "color:green").await?;
        click_control(&session.page, "length:15").await?;
        ensure!(state(&session.page).await?["selectedColor"] == "green");
        session.close().await?;
    }

    let duplicate = json!({
        "design": {
            "tubes": [],
            "connectors": [
                {"id":"c_dup","type":1,"position":[0,0,0],"direction":[4,0,0,0],"visible":true,"bitmask":4095,"id1":0,"id2":0},
                {"id":"c_dup","type":1,"position":[0,400,0],"direction":[4,0,0,0],"visible":true,"bitmask":4095,"id1":0,"id2":0}
            ],
            "panels":[],"slides":[],"corners":[],"bridges":[]
        },
        "selectedColor":"random","selectedLength":35
    });
    let session = open_session(
        Engine::Chromium,
        url,
        PageOptions::default(),
        Some(&duplicate),
    )
    .await?;
    let current = state(&session.page).await?;
    let ids = current["design"]["connectors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|connector| connector["id"].as_str().unwrap().to_owned())
        .collect::<std::collections::HashSet<_>>();
    ensure!(ids.len() == 2, "duplicate IDs were not repaired");
    click_world(&session.page, [0.0, 400.0, 0.0]).await?;
    ensure!(state(&session.page).await?["selectedId"] == current["design"]["connectors"][1]["id"]);
    ensure!(
        state(&session.page)
            .await?
            .pointer("/controls/viewport:arrow:+X")
            .is_some()
    );
    session.close().await?;
    println!("high-DPI controls and duplicate ID repair: PASS");
    Ok(())
}

pub async fn run(url: &str) -> Result<()> {
    test_root(url).await?;
    test_files(url).await?;
    test_tube_and_panel_controls(url).await?;
    test_parts_and_mobile(url).await?;
    test_dpr_and_duplicate_ids(url).await?;
    println!("Rust browser visible-click matrix: PASS");
    Ok(())
}
