use anyhow::{Result, ensure};

use crate::common::{Engine, PageOptions, click_control, open_session, state, wait_until};

pub async fn run(url: &str) -> Result<()> {
    for (name, engine) in [
        ("chromium", Engine::Chromium),
        ("firefox", Engine::Firefox),
        ("webkit", Engine::WebKit),
    ] {
        let session = open_session(engine, url, PageOptions::default(), None).await?;
        let page = &session.page;
        ensure!(state(page).await?.pointer("/controls/viewport").is_some());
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
        let visible: bool = page
            .eval(
                "(() => {
                  const canvas = document.querySelector('canvas');
                  const rect = canvas.getBoundingClientRect();
                  return rect.width > 0 && rect.height > 0;
                })()",
            )
            .await?;
        ensure!(visible);
        click_control(page, "color:red").await?;
        wait_until(page, 5000, |state| state["selectedColor"] == "red").await?;
        session.close().await?;
        println!("Rust browser {name}: PASS");
    }
    Ok(())
}
