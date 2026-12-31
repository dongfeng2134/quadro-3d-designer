use anyhow::{Result, ensure};
use serde_json::json;

use crate::{
    common::{
        Engine, PageOptions, Point, Rect, open_session, repository_root, state, visual_rect,
        wait_until,
    },
    math::project_qdf,
};

async fn clip(
    page: &std::sync::Arc<ferridriver::Page>,
    name: &str,
    point: Point,
) -> Result<Vec<u8>> {
    let path = repository_root()
        .join("tests/ui/actual-rust")
        .join(format!("{name}.png"));
    std::fs::create_dir_all(path.parent().unwrap())?;
    let bytes = page.screenshot().await?;
    let image = image::load_from_memory(&bytes)?.to_rgb8();
    let x = (point.x - 90.0).round().max(0.0) as u32;
    let y = (point.y - 90.0).round().max(0.0) as u32;
    image::imageops::crop_imm(&image, x, y, 180, 180)
        .to_image()
        .save(path)?;
    Ok(bytes)
}

pub async fn run(url: &str) -> Result<()> {
    let design = json!({
        "design": {
            "tubes": [
                {"id":"t_vertical","colorId":4,"color":"blue","position":[0,0,0],"direction":[0,4,0,0],"length":35,"visible":true}
            ],
            "connectors": [
                {"id":"c_origin","type":1,"position":[0,0,0],"direction":[4,0,0,0],"visible":true,"bitmask":4095,"id1":0,"id2":0},
                {"id":"c_top","type":1,"position":[0,400,0],"direction":[4,0,0,0],"visible":true,"bitmask":4095,"id1":0,"id2":0}
            ],
            "panels":[],"slides":[],"corners":[],"bridges":[]
        },
        "selectedColor":"blue",
        "selectedLength":35
    });
    let session =
        open_session(Engine::Chromium, url, PageOptions::default(), Some(&design)).await?;
    let page = &session.page;
    let current = state(page).await?;
    let viewport: Rect = serde_json::from_value(current["controls"]["viewport"].clone())?;
    let top = project_qdf(&viewport, [0.0, 400.0, 0.0]);
    let bottom = project_qdf(&viewport, [0.0, 0.0, 0.0]);

    let before_hover = page.screenshot().await?;
    page.mouse().r#move(top.x, top.y).await?;
    wait_until(page, 4000, |state| state["hoveredId"] == "c_top").await?;
    page.wait_for_timeout(300).await;
    let after_hover = page.screenshot().await?;
    ensure!(after_hover != before_hover);
    clip(page, "connector-hover", top).await?;

    page.mouse().click(top.x, top.y).await?;
    wait_until(page, 4000, |state| state["selectedId"] == "c_top").await?;
    page.wait_for_timeout(400).await;
    ensure!(
        state(page)
            .await?
            .pointer("/controls/viewport:arrow:+Y")
            .is_some()
    );
    let arrows = clip(page, "connector-arrows", top).await?;

    let plus_y = visual_rect(page, "viewport:arrow:+Y").await?;
    page.mouse()
        .r#move(
            (plus_y.left + plus_y.right) / 2.0,
            (plus_y.top + plus_y.bottom) / 2.0,
        )
        .await?;
    page.wait_for_timeout(300).await;
    let arrow_hover = clip(page, "connector-arrow-hover", top).await?;
    ensure!(arrow_hover != arrows);

    page.mouse().r#move(top.x, top.y).await?;
    page.wait_for_timeout(250).await;
    page.mouse().click(top.x, top.y).await?;
    page.wait_for_timeout(300).await;
    let arrow_keys = state(page).await?["controls"]
        .as_object()
        .unwrap()
        .keys()
        .filter(|key| key.starts_with("viewport:arrow:"))
        .count();
    ensure!(arrow_keys == 0);
    page.mouse().click(top.x, top.y).await?;
    page.wait_for_timeout(400).await;
    let reopened = clip(page, "connector-arrows-reopened", top).await?;
    ensure!(reopened == arrows);

    page.mouse().click(bottom.x, bottom.y).await?;
    wait_until(page, 4000, |state| state["selectedId"] == "c_origin").await?;
    page.mouse().r#move(top.x, top.y).await?;
    page.mouse().down().await?;
    page.mouse().r#move(top.x + 5.0, top.y + 5.0).await?;
    page.mouse().up().await?;
    wait_until(page, 4000, |state| state["selectedId"] == "c_top").await?;
    page.wait_for_timeout(350).await;
    let from_bottom = clip(page, "connector-arrows-from-bottom", top).await?;
    ensure!(from_bottom == arrows);
    session.close().await?;
    println!("connector hover/arrow visual parity: PASS");
    Ok(())
}
