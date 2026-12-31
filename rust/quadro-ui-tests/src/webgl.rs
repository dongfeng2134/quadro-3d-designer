use anyhow::{Result, ensure};

use crate::common::{Engine, PageOptions, click_control, open_session, state, wait_until};

pub async fn run(url: &str) -> Result<()> {
    let session = open_session(
        Engine::Chromium,
        url,
        PageOptions {
            launch_args: &["--disable-features=WebGPU"],
            ..PageOptions::default()
        },
        None,
    )
    .await?;
    let page = &session.page;
    ensure!(state(page).await?["preview"] == false);
    ensure!(
        state(page)
            .await?
            .pointer("/controls/viewport:zoom-in")
            .is_some()
    );
    ensure!(
        state(page)
            .await?
            .pointer("/controls/viewport:zoom-out")
            .is_some()
    );
    click_control(page, "color:green").await?;
    wait_until(page, 5000, |state| state["selectedColor"] == "green").await?;
    session.close().await?;
    println!("Rust browser WebGL fallback: PASS");
    Ok(())
}
