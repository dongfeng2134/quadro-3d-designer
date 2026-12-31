use anyhow::{Result, ensure};
use serde_json::json;

use crate::common::{
    Engine, PageOptions, click_control, open_session, push_actions, state, wait_until,
};

pub async fn run(url: &str) -> Result<()> {
    let session = open_session(Engine::Chromium, url, PageOptions::default(), None).await?;
    let page = &session.page;
    page.mouse().click(720.0, 450.0).await?;
    page.wait_for_timeout(150).await;
    wait_until(page, 10_000, |state| state["selectedId"] == "c_origin").await?;

    for control in [
        "color:red",
        "length:35",
        "viewport:arrow:+X",
        "viewport:zoom-in",
        "viewport:zoom-out",
        "undo",
        "redo",
    ] {
        ensure!(
            state(page)
                .await?
                .pointer(&format!("/controls/{control}"))
                .is_some(),
            "missing control rect: {control}"
        );
    }

    click_control(page, "color:green").await?;
    ensure!(state(page).await?["selectedColor"] == "green");
    click_control(page, "color:red").await?;
    ensure!(state(page).await?["selectedColor"] == "red");
    click_control(page, "viewport:arrow:+X").await?;
    let mut current = state(page).await?;
    ensure!(current["design"]["tubes"].as_array().map(Vec::len) == Some(1));
    ensure!(current["design"]["connectors"].as_array().map(Vec::len) == Some(2));
    ensure!(current["history"] == json!({"past": 1, "future": 0}));
    ensure!(current["design"]["tubes"][0]["color"] == "red");
    let horizontal = current["design"]["tubes"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let horizontal_end = current["design"]["connectors"][1]["id"]
        .as_str()
        .unwrap()
        .to_owned();

    click_control(page, "undo").await?;
    current = state(page).await?;
    ensure!(current["design"]["tubes"].as_array().map(Vec::len) == Some(0));
    ensure!(current["history"] == json!({"past": 0, "future": 1}));
    click_control(page, "redo").await?;
    ensure!(
        state(page).await?["design"]["tubes"]
            .as_array()
            .map(Vec::len)
            == Some(1)
    );

    page.mouse().click(720.0, 450.0).await?;
    page.wait_for_timeout(150).await;
    crate::common::control_combo(page, "z").await?;
    ensure!(
        state(page).await?["design"]["tubes"]
            .as_array()
            .map(Vec::len)
            == Some(0)
    );
    crate::common::control_combo(page, "y").await?;
    ensure!(
        state(page).await?["design"]["tubes"]
            .as_array()
            .map(Vec::len)
            == Some(1)
    );

    ensure!(
        state(page)
            .await?
            .pointer("/controls/viewport:arrow:+X")
            .is_some()
    );
    click_control(page, "connector:diagonal").await?;
    current = state(page).await?;
    ensure!(current["diagonal"] == true);
    ensure!(current.pointer("/controls/viewport:arrow:+X+Y").is_some());
    click_control(page, "viewport:arrow:+X+Y").await?;
    current = state(page).await?;
    ensure!(current["design"]["corners"].as_array().map(Vec::len) == Some(1));
    ensure!(current["design"]["corners"][0]["jointPos"][0] == 0);
    ensure!(
        current["design"]["corners"][0]["socketPos"][1]
            .as_f64()
            .unwrap()
            > 0.0
    );
    click_control(page, "undo").await?;
    ensure!(
        state(page).await?["design"]["corners"]
            .as_array()
            .map(Vec::len)
            == Some(0)
    );

    push_actions(
        page,
        &[
            json!({"type": "ADD_TUBE", "connectorId": "c_origin", "direction": [0, 1, 0]}),
            json!({"type": "ADD_TUBE", "connectorId": horizontal_end, "direction": [0, 1, 0]}),
        ],
    )
    .await?;
    current = state(page).await?;
    let vertical = current["design"]["tubes"][1]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let vertical_end = current["design"]["connectors"]
        .as_array()
        .unwrap()
        .iter()
        .find(|connector| connector["position"][0] == 0 && connector["position"][1] == 400)
        .and_then(|connector| connector["id"].as_str())
        .unwrap()
        .to_owned();
    push_actions(
        page,
        &[json!({"type": "ADD_TUBE", "connectorId": vertical_end, "direction": [1, 0, 0]})],
    )
    .await?;
    current = state(page).await?;
    ensure!(current["design"]["tubes"].as_array().map(Vec::len) == Some(4));
    let top_horizontal = current["design"]["tubes"][3]["id"]
        .as_str()
        .unwrap()
        .to_owned();

    push_actions(
        page,
        &[
            json!({"type": "ADD_PANEL", "tubeId": horizontal}),
            json!({"type": "ADD_PANEL", "tubeId": vertical}),
        ],
    )
    .await?;
    current = state(page).await?;
    ensure!(current["design"]["panels"].as_array().map(Vec::len) == Some(1));
    ensure!(
        current["design"]["panels"][0]["corners"]
            == json!([[0, 0, 0], [400, 0, 0], [400, 400, 0], [0, 400, 0]])
    );
    let panel_id = current["design"]["panels"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();

    push_actions(
        page,
        &[
            json!({"type": "SET_PANEL_MATERIAL", "panelId": panel_id, "material": "glass"}),
            json!({"type": "FLIP_PANEL", "panelId": panel_id}),
            json!({"type": "EDIT_PANEL_COLOR", "panelId": panel_id, "color": "#3182ce"}),
        ],
    )
    .await?;
    current = state(page).await?;
    ensure!(current["design"]["panels"][0]["material"] == "glass");
    ensure!(current["design"]["panels"][0]["normalFlip"] == true);
    ensure!(current["design"]["panels"][0]["color"] == "#3182ce");

    push_actions(
        page,
        &[
            json!({"type": "ADD_SLIDE", "tubeId": horizontal}),
            json!({"type": "ADD_SLIDE", "tubeId": vertical}),
        ],
    )
    .await?;
    ensure!(
        state(page).await?["design"]["slides"]
            .as_array()
            .map(Vec::len)
            == Some(1)
    );
    push_actions(
        page,
        &[
            json!({"type": "ADD_BRIDGE", "tubeId": horizontal}),
            json!({"type": "ADD_BRIDGE", "tubeId": top_horizontal}),
        ],
    )
    .await?;
    current = state(page).await?;
    ensure!(current["design"]["bridges"].as_array().map(Vec::len) == Some(1));

    let before_protected_delete = current["design"]["tubes"].as_array().unwrap().len();
    push_actions(
        page,
        &[
            json!({"type": "SELECT", "id": horizontal}),
            json!({"type": "DELETE_SELECTED"}),
        ],
    )
    .await?;
    current = state(page).await?;
    ensure!(current["design"]["tubes"].as_array().unwrap().len() == before_protected_delete);
    ensure!(current["toast"] == "toast.panelBoundary");

    push_actions(
        page,
        &[
            json!({"type": "DELETE_PANEL", "panelId": panel_id}),
            json!({"type": "SELECT", "id": horizontal}),
            json!({"type": "DELETE_SELECTED"}),
        ],
    )
    .await?;
    current = state(page).await?;
    ensure!(current["design"]["panels"].as_array().map(Vec::len) == Some(0));
    ensure!(current["design"]["tubes"].as_array().unwrap().len() == before_protected_delete - 1);

    let saved: String = page.eval("localStorage.getItem('quadro-autosave')").await?;
    ensure!(saved.contains("\"design\""));
    let before_clear = state(page).await?["design"].clone();
    click_control(page, "file:clear").await?;
    ensure!(state(page).await?["design"] == before_clear);
    ensure!(
        state(page)
            .await?
            .pointer("/controls/dialog:clear-confirm")
            .is_some()
    );
    click_control(page, "dialog:clear-cancel").await?;
    ensure!(state(page).await?["design"] == before_clear);
    click_control(page, "file:clear").await?;
    click_control(page, "dialog:clear-confirm").await?;
    current = state(page).await?;
    ensure!(current["design"]["tubes"].as_array().map(Vec::len) == Some(0));
    ensure!(current["design"]["connectors"].as_array().map(Vec::len) == Some(1));
    ensure!(current["design"]["connectors"][0]["id"] == "c_origin");

    let saved_before_preview = page
        .eval::<String>("localStorage.getItem('quadro-autosave')")
        .await?;
    let preview = session.new_page().await?;
    preview.goto(&format!("{url}?preview=1")).await?;
    wait_until(&preview, 30_000, |state| {
        state.pointer("/controls/viewport").is_some()
    })
    .await?;
    current = state(&preview).await?;
    ensure!(current["preview"] == true);
    ensure!(current["design"]["tubes"].as_array().map(Vec::len) == Some(0));
    push_actions(
        &preview,
        &[json!({"type": "ADD_TUBE", "connectorId": "c_origin", "direction": [1, 0, 0]})],
    )
    .await?;
    current = state(&preview).await?;
    ensure!(current["design"]["tubes"].as_array().map(Vec::len) == Some(0));
    ensure!(current["toast"] == "toast.previewReadOnly");
    ensure!(
        preview
            .eval::<String>("localStorage.getItem('quadro-autosave')")
            .await?
            == saved_before_preview
    );
    session.close().await?;
    println!("Rust browser reducer integration: PASS");
    Ok(())
}
