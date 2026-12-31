use anyhow::{Result, ensure};
use ferridriver::options::{FilePayload, InputFiles};
use serde_json::Value;

use crate::{
    common::{
        DESKTOP, Engine, PageOptions, Rect, click_control, control_combo, logical_to_css,
        open_session, repository_root, rich_state, state, wait_until,
    },
    math::project_qdf,
};

fn viewport(state: &Value) -> Result<Rect> {
    Ok(serde_json::from_value(
        state
            .pointer("/controls/viewport")
            .ok_or_else(|| anyhow::anyhow!("missing viewport"))?
            .clone(),
    )?)
}

async fn click_world(page: &std::sync::Arc<ferridriver::Page>, point: [f64; 3]) -> Result<()> {
    let viewport = viewport(&state(page).await?)?;
    let css = logical_to_css(page, project_qdf(&viewport, point)).await?;
    page.mouse().click(css.x, css.y).await?;
    page.wait_for_timeout(180).await;
    Ok(())
}

async fn test_keyboard(url: &str) -> Result<()> {
    let session = open_session(Engine::Chromium, url, PageOptions::default(), None).await?;
    let page = &session.page;
    click_world(page, [0.0, 0.0, 0.0]).await?;
    ensure!(state(page).await?["selectedId"] == "c_origin");
    click_control(page, "viewport:arrow:+X").await?;
    let created = state(page).await?;
    ensure!(created["design"]["tubes"].as_array().map(Vec::len) == Some(1));
    let tube_id = created["design"]["tubes"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    click_world(page, [200.0, 0.0, 0.0]).await?;
    ensure!(state(page).await?["selectedId"] == tube_id);
    page.keyboard().press("Delete").await?;
    wait_until(page, 5000, |state| {
        state["design"]["tubes"].as_array().map(Vec::len) == Some(0)
    })
    .await?;
    control_combo(page, "z").await?;
    wait_until(page, 5000, |state| {
        state["design"]["tubes"].as_array().map(Vec::len) == Some(1)
    })
    .await?;
    click_world(page, [200.0, 0.0, 0.0]).await?;
    page.keyboard().press("Backspace").await?;
    wait_until(page, 5000, |state| {
        state["design"]["tubes"].as_array().map(Vec::len) == Some(0)
    })
    .await?;
    control_combo(page, "z").await?;
    control_combo(page, "y").await?;
    ensure!(
        state(page).await?["design"]["tubes"]
            .as_array()
            .map(Vec::len)
            == Some(0)
    );

    click_control(page, "file:clear").await?;
    ensure!(
        state(page)
            .await?
            .pointer("/controls/dialog:clear-confirm")
            .is_some()
    );
    page.keyboard().press("Escape").await?;
    wait_until(page, 5000, |state| {
        state.pointer("/controls/dialog:clear-confirm").is_none()
    })
    .await?;
    session.close().await?;
    println!("keyboard shortcuts: PASS");
    Ok(())
}

async fn upload(page: &std::sync::Arc<ferridriver::Page>, payload: FilePayload) -> Result<()> {
    page.eval::<()>(
        "(() => {
          if (!window.__quadro_file_picker_stub) {
            window.__quadro_file_picker_stub = true;
            const original = HTMLInputElement.prototype.click;
            HTMLInputElement.prototype.click = function() {
              if (this.type === 'file') {
                window.__quadro_file_input = this;
                return;
              }
              return original.call(this);
            };
          }
          window.__quadro_file_input = null;
        })()",
    )
    .await?;
    click_control(page, "file:import").await?;
    let has_input: bool = page.eval("!!window.__quadro_file_input").await?;
    ensure!(
        has_input,
        "visible import control did not create a file input"
    );
    page.locator("input[type=file]")
        .set_input_files(InputFiles::Payloads(vec![payload]))
        .await?;
    page.wait_for_timeout(250).await;
    Ok(())
}

async fn test_imports(url: &str) -> Result<()> {
    let session = open_session(Engine::Chromium, url, PageOptions::default(), None).await?;
    let page = &session.page;
    let before = state(page).await?["design"].clone();
    upload(
        page,
        FilePayload {
            name: "broken.json".to_owned(),
            mime_type: "application/json".to_owned(),
            buffer: b"{not valid json".to_vec(),
        },
    )
    .await?;
    wait_until(page, 5000, |state| {
        state["toast"]
            .as_str()
            .is_some_and(|toast| toast.to_ascii_lowercase().contains("import failed"))
    })
    .await?;
    ensure!(state(page).await?["design"] == before);

    let qdf = std::fs::read(repository_root().join("tests/ui/fixtures/a0128.qdf"))?;
    upload(
        page,
        FilePayload {
            name: "a0128.qdf".to_owned(),
            mime_type: "text/plain".to_owned(),
            buffer: qdf,
        },
    )
    .await?;
    let current = wait_until(page, 8000, |state| {
        state["design"]["tubes"].as_array().map(Vec::len) == Some(63)
            && state["design"]["connectors"].as_array().map(Vec::len) == Some(38)
    })
    .await?;
    ensure!(
        current["toast"]
            .as_str()
            .unwrap_or_default()
            .contains("a0128.qdf")
    );
    session.close().await?;
    println!("import errors and QDF: PASS");
    Ok(())
}

async fn test_persistence(url: &str) -> Result<()> {
    let session = open_session(Engine::Chromium, url, PageOptions::default(), None).await?;
    let page = &session.page;
    click_control(page, "color:green").await?;
    click_control(page, "length:15").await?;
    click_world(page, [0.0, 0.0, 0.0]).await?;
    click_control(page, "viewport:arrow:+X").await?;
    let current = state(page).await?;
    ensure!(current["design"]["tubes"][0]["color"] == "green");
    ensure!(current["design"]["tubes"][0]["length"] == 15);
    page.reload().await?;
    wait_until(page, 30_000, |state| {
        state.pointer("/controls/viewport").is_some()
    })
    .await?;
    let current = state(page).await?;
    ensure!(current["design"]["tubes"].as_array().map(Vec::len) == Some(1));
    ensure!(current["design"]["tubes"][0]["color"] == "green");
    ensure!(current["design"]["tubes"][0]["length"] == 15);
    ensure!(current["selectedColor"] == "green");
    ensure!(current["selectedLength"] == 15);
    session.close().await?;
    println!("reload persistence: PASS");
    Ok(())
}

async fn test_exports(url: &str) -> Result<()> {
    let saved = rich_state();
    let session = open_session(
        Engine::Chromium,
        url,
        PageOptions {
            viewport: DESKTOP,
            ..PageOptions::default()
        },
        Some(&saved),
    )
    .await?;
    let page = &session.page;
    let current = state(page).await?;
    page.eval::<()>(
        "(() => {
          window.__quadro_download = null;
          const original = HTMLAnchorElement.prototype.click;
          HTMLAnchorElement.prototype.click = function() {
            if (!this.download) return original.call(this);
            const result = { name: this.download, ready: false, text: '' };
            window.__quadro_download = result;
            fetch(this.href).then(response => response.text()).then(text => {
              result.text = text;
              result.ready = true;
            });
          };
        })()",
    )
    .await?;

    click_control(page, "file:export-json").await?;
    let download = wait_download(page).await?;
    ensure!(download["name"] == "design.json");
    let json = serde_json::from_str::<Value>(download["text"].as_str().unwrap())?;
    ensure!(json == current["design"]);

    page.eval::<()>("window.__quadro_download = null").await?;
    click_control(page, "file:export-qdf").await?;
    let download = wait_download(page).await?;
    ensure!(download["name"] == "design.qdf");
    let qdf = download["text"].as_str().unwrap_or_default();
    ensure!(qdf.contains("tube2{"));
    ensure!(qdf.contains("connector3{"));
    ensure!(!qdf.contains("\"panel\""));
    session.close().await?;
    println!("JSON/QDF export fidelity: PASS");
    Ok(())
}

async fn wait_download(page: &std::sync::Arc<ferridriver::Page>) -> Result<Value> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        let value: Value = page.eval("window.__quadro_download").await?;
        if value["ready"] == true {
            return Ok(value);
        }
        if std::time::Instant::now() >= deadline {
            anyhow::bail!("timed out waiting for download payload");
        }
        page.wait_for_timeout(20).await;
    }
}

async fn test_language_a11y(url: &str) -> Result<()> {
    let session = open_session(Engine::Chromium, url, PageOptions::default(), None).await?;
    let page = &session.page;
    let snapshot: Value = page
        .eval(
            "(() => {
              const root = document.getElementById('quadro-a11y');
              return {
                text: root?.textContent ?? '',
                buttons: [...(root?.querySelectorAll('button') ?? [])].map(button => ({
                  label: button.textContent,
                  disabled: button.disabled,
                })),
              };
            })()",
        )
        .await?;
    ensure!(
        snapshot["text"]
            .as_str()
            .unwrap_or_default()
            .contains("Undo")
    );
    ensure!(
        snapshot["buttons"]
            .as_array()
            .unwrap()
            .iter()
            .any(|button| {
                button["label"]
                    .as_str()
                    .unwrap_or_default()
                    .contains("Undo")
                    && button["disabled"] == true
            })
    );
    click_control(page, "layout:language").await?;
    ensure!(state(page).await?["language"] == "zh");
    let snapshot: Value = page
        .eval("document.getElementById('quadro-a11y')?.textContent ?? ''")
        .await?;
    let snapshot = snapshot.as_str().unwrap_or_default();
    ensure!(snapshot.contains("撤销"));
    ensure!(snapshot.contains("重做"));
    click_control(page, "layout:language").await?;
    ensure!(state(page).await?["language"] == "en");
    session.close().await?;
    println!("language and accessibility: PASS");
    Ok(())
}

pub async fn run(url: &str) -> Result<()> {
    test_keyboard(url).await?;
    test_imports(url).await?;
    test_persistence(url).await?;
    test_exports(url).await?;
    test_language_a11y(url).await?;
    println!("Rust browser regression gaps: PASS");
    Ok(())
}
