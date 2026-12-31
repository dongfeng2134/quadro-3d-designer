use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, anyhow, bail};
use ferridriver::{
    Browser, ContextRef, Page,
    browser_type::{BrowserType, chromium, firefox, webkit},
    options::{
        BrowserContextOptions, InitScriptSource, LaunchOptions, MouseButton, ScreenshotOptions,
        ViewportOption,
    },
};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    task::JoinHandle,
};

pub const DESKTOP: (i64, i64) = (1440, 900);
pub const MOBILE: (i64, i64) = (390, 844);

#[derive(Clone, Copy, Debug)]
pub enum Engine {
    Chromium,
    Firefox,
    WebKit,
}

#[derive(Clone, Copy, Debug)]
pub struct PageOptions {
    pub viewport: (i64, i64),
    pub dpr: f64,
    pub has_touch: bool,
    pub language: &'static str,
    pub launch_args: &'static [&'static str],
}

impl Default for PageOptions {
    fn default() -> Self {
        Self {
            viewport: DESKTOP,
            dpr: 1.0,
            has_touch: false,
            language: "en",
            launch_args: &[],
        }
    }
}

#[derive(Deserialize, Clone, Copy, Debug)]
pub struct Rect {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

#[derive(Deserialize, Clone, Copy, Debug)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Mapping {
    left: f64,
    top: f64,
    scale_x: f64,
    scale_y: f64,
}

pub struct PageSession {
    browser: Browser,
    context: ContextRef,
    pub page: Arc<Page>,
}

impl PageSession {
    pub async fn close(self) -> Result<()> {
        self.browser.close().await.context("close browser")
    }

    pub async fn new_page(&self) -> Result<Arc<Page>> {
        self.context.new_page().await.context("create page")
    }
}

pub fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

pub fn dist_dir() -> PathBuf {
    repository_root().join("rust/quadro-web/dist")
}

pub async fn serve_dist() -> Result<(String, JoinHandle<()>)> {
    let root = dist_dir();
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .context("bind static server")?;
    let address = listener.local_addr().context("static server address")?;
    let task = tokio::spawn(async move {
        loop {
            let Ok((mut socket, _)) = listener.accept().await else {
                break;
            };
            let root = root.clone();
            tokio::spawn(async move {
                let mut request = vec![0_u8; 8192];
                let Ok(read) = socket.read(&mut request).await else {
                    return;
                };
                let text = String::from_utf8_lossy(&request[..read]);
                let path = text
                    .lines()
                    .next()
                    .and_then(|line| line.split_whitespace().nth(1))
                    .unwrap_or("/");
                let path = path.split('?').next().unwrap_or(path);
                let relative = if path == "/" {
                    "index.html"
                } else {
                    path.trim_start_matches('/')
                };
                let Ok(relative) = urlencoding::decode(relative) else {
                    return;
                };
                if relative.split(['/', '\\']).any(|part| part == "..") {
                    let _ = socket
                        .write_all(b"HTTP/1.1 403 Forbidden\r\ncontent-length: 0\r\n\r\n")
                        .await;
                    return;
                }
                let file = root.join(relative.as_ref());
                let Ok(body) = tokio::fs::read(&file).await else {
                    let _ = socket
                        .write_all(b"HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\n\r\n")
                        .await;
                    return;
                };
                let content_type = match file.extension().and_then(|value| value.to_str()) {
                    Some("html") => "text/html; charset=utf-8",
                    Some("js") => "text/javascript; charset=utf-8",
                    Some("wasm") => "application/wasm",
                    Some("svg") => "image/svg+xml",
                    _ => "application/octet-stream",
                };
                let headers = format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: {content_type}\r\ncontent-length: {}\r\ncache-control: no-store\r\nconnection: close\r\n\r\n",
                    body.len()
                );
                let _ = socket.write_all(headers.as_bytes()).await;
                let _ = socket.write_all(&body).await;
            });
        }
    });
    Ok((format!("http://{address}"), task))
}

fn factory(engine: Engine) -> BrowserType {
    match engine {
        Engine::Chromium => chromium(),
        Engine::Firefox => firefox(),
        Engine::WebKit => webkit(),
    }
}

pub async fn open_session(
    engine: Engine,
    url: &str,
    options: PageOptions,
    saved_state: Option<&Value>,
) -> Result<PageSession> {
    let browser = factory(engine)
        .launch(LaunchOptions {
            headless: Some(true),
            channel: (matches!(engine, Engine::Chromium) && options.launch_args.is_empty())
                .then(|| "chromium".to_owned()),
            args: options
                .launch_args
                .iter()
                .map(|value| (*value).to_owned())
                .collect(),
            firefox_user_prefs: matches!(engine, Engine::Firefox).then(|| {
                [
                    ("gfx.webrender.software".to_owned(), json!(true)),
                    ("webgl.disabled".to_owned(), json!(false)),
                    ("webgl.enable-webgl2".to_owned(), json!(true)),
                    ("webgl.force-enabled".to_owned(), json!(true)),
                ]
                .into_iter()
                .collect()
            }),
            ..LaunchOptions::default()
        })
        .await
        .with_context(|| format!("launch {engine:?}"))?;
    let context = browser
        .new_context()
        .options(BrowserContextOptions {
            viewport: ViewportOption::Size {
                width: options.viewport.0,
                height: options.viewport.1,
            },
            device_scale_factor: Some(options.dpr),
            has_touch: Some(options.has_touch),
            is_mobile: Some(options.has_touch),
            accept_downloads: Some(true),
            ..BrowserContextOptions::default()
        })
        .await
        .with_context(|| format!("create {engine:?} context"))?;
    let page = context.new_page().await.context("create page")?;
    let state = saved_state.cloned().unwrap_or(Value::Null);
    page.add_init_script(
        InitScriptSource::Function {
            body: "(arg) => {
          if (sessionStorage.getItem('__quadro_test_seeded')) return;
          sessionStorage.setItem('__quadro_test_seeded', '1');
          localStorage.setItem('quadro-lang', arg.language);
          if (arg.state === null) localStorage.removeItem('quadro-autosave');
          else localStorage.setItem('quadro-autosave', JSON.stringify(arg.state));
        }"
            .to_owned(),
        },
        Some(json!({
            "state": state,
            "language": options.language,
        })),
    )
    .await
    .context("install initial storage script")?;
    let page = page;
    page.goto(url).await.context("open application")?;
    if let Err(error) = wait_for_app(&page).await {
        let status = page
            .eval("document.querySelector('#status')?.textContent ?? ''")
            .await
            .unwrap_or_else(|_| "<unavailable>".to_owned());
        return Err(error).with_context(|| {
            format!(
                "wait for {engine:?} application at {}; status={status:?}",
                page.url()
            )
        });
    }
    Ok(PageSession {
        browser,
        context,
        page,
    })
}

pub async fn wait_for_app(page: &Arc<Page>) -> Result<()> {
    wait_until(page, 60_000, |state| {
        state.pointer("/controls/viewport").is_some()
    })
    .await?;
    let mut previous = String::new();
    for _ in 0..30 {
        let signature: String = page
            .eval(
                "() => {
                  const app = window.__QUADRO_TEST_STATE__;
                  const viewport = app.controls.viewport;
                  return [
                    viewport.left,
                    viewport.top,
                    viewport.right,
                    viewport.bottom,
                    app.pixelsPerPoint,
                  ].join('|');
                }",
            )
            .await?;
        if signature == previous {
            page.wait_for_timeout(200).await;
            return Ok(());
        }
        previous = signature;
        page.wait_for_timeout(100).await;
    }
    bail!("application layout did not stabilize")
}

pub async fn wait_until(
    page: &Arc<Page>,
    timeout_ms: u64,
    predicate: impl Fn(&Value) -> bool,
) -> Result<Value> {
    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    loop {
        if let Ok(state) = state(page).await
            && predicate(&state)
        {
            return Ok(state);
        }
        if Instant::now() >= deadline {
            bail!("timed out waiting for application state");
        }
        page.wait_for_timeout(20).await;
    }
}

pub async fn state(page: &Arc<Page>) -> Result<Value> {
    page.eval("window.__QUADRO_TEST_STATE__")
        .await
        .context("read test state")
}

async fn mapping(page: &Arc<Page>) -> Result<Mapping> {
    page.eval(
        "(() => {
          const canvas = document.querySelector('canvas');
          const css = canvas.getBoundingClientRect();
          const app = window.__QUADRO_TEST_STATE__;
          return {
            left: css.left,
            top: css.top,
            scaleX: app.pixelsPerPoint * css.width / canvas.width,
            scaleY: app.pixelsPerPoint * css.height / canvas.height,
          };
        })()",
    )
    .await
    .context("canvas mapping")
}

pub fn control_rect(state: &Value, key: &str) -> Result<Rect> {
    let value = state
        .pointer(&format!("/controls/{key}"))
        .ok_or_else(|| anyhow!("missing control: {key}"))?;
    serde_json::from_value(value.clone()).with_context(|| format!("control rect {key}"))
}

pub async fn visual_rect(page: &Arc<Page>, key: &str) -> Result<Rect> {
    let state = state(page).await?;
    let rect = control_rect(&state, key)?;
    let map = mapping(page).await?;
    Ok(Rect {
        left: map.left + rect.left * map.scale_x,
        top: map.top + rect.top * map.scale_y,
        right: map.left + rect.right * map.scale_x,
        bottom: map.top + rect.bottom * map.scale_y,
    })
}

pub async fn ensure_visible(page: &Arc<Page>, key: &str, scroll_region: &str) -> Result<Rect> {
    for _ in 0..14 {
        let rect = visual_rect(page, key).await?;
        let bounds: Value = page
            .eval("({ width: window.innerWidth, height: window.innerHeight })")
            .await?;
        let width = bounds["width"].as_f64().unwrap_or_default();
        let height = bounds["height"].as_f64().unwrap_or_default();
        if rect.left >= 0.0 && rect.right <= width && rect.top >= 0.0 && rect.bottom <= height {
            return Ok(rect);
        }
        let region = if scroll_region == "auto" {
            if rect.right <= 240.0 {
                "toolbar"
            } else if rect.left >= width - 240.0 {
                "parts"
            } else {
                "toolbar"
            }
        } else {
            scroll_region
        };
        let (x, y) = if region == "parts" {
            (width - 100.0, height * 0.45)
        } else if width < 768.0 {
            (width * 0.5, 610.0)
        } else {
            (112.0, height * 0.55)
        };
        page.mouse().r#move(x, y).await?;
        page.mouse()
            .wheel(0.0, if rect.top < 0.0 { -420.0 } else { 420.0 })
            .await?;
        page.wait_for_timeout(140).await;
    }
    bail!("control did not become visible: {key}")
}

pub async fn click_control(page: &Arc<Page>, key: &str) -> Result<()> {
    click_control_in(page, key, "auto").await
}

pub async fn click_control_in(page: &Arc<Page>, key: &str, scroll_region: &str) -> Result<()> {
    let rect = ensure_visible(page, key, scroll_region).await?;
    page.mouse()
        .click(
            (rect.left + rect.right) / 2.0,
            (rect.top + rect.bottom) / 2.0,
        )
        .await?;
    page.wait_for_timeout(180).await;
    Ok(())
}

pub async fn logical_to_css(page: &Arc<Page>, point: Point) -> Result<Point> {
    let map = mapping(page).await?;
    Ok(Point {
        x: map.left + point.x * map.scale_x,
        y: map.top + point.y * map.scale_y,
    })
}

pub async fn mouse_drag(
    page: &Arc<Page>,
    from: Point,
    to: Point,
    button: MouseButton,
    steps: u32,
) -> Result<()> {
    page.mouse().r#move(from.x, from.y).await?;
    page.mouse().down().button(button).await?;
    for step in 1..=steps {
        let fraction = f64::from(step) / f64::from(steps);
        page.mouse()
            .r#move(
                from.x + (to.x - from.x) * fraction,
                from.y + (to.y - from.y) * fraction,
            )
            .await?;
    }
    page.mouse().up().button(button).await?;
    page.wait_for_timeout(180).await;
    Ok(())
}

pub async fn control_combo(page: &Arc<Page>, key: &str) -> Result<()> {
    page.keyboard().down("Control").await?;
    page.wait_for_timeout(40).await;
    page.keyboard().down(key).await?;
    page.wait_for_timeout(80).await;
    page.keyboard().up(key).await?;
    page.keyboard().up("Control").await?;
    page.wait_for_timeout(180).await;
    Ok(())
}

pub async fn push_actions(page: &Arc<Page>, actions: &[Value]) -> Result<()> {
    page.eval_with::<()>(
        "(actions) => {
          for (const action of actions) {
            window.__QUADRO_PUSH_ACTION__(JSON.stringify(action));
          }
        }",
        &actions,
    )
    .await?;
    page.mouse().r#move(1.0, 1.0).await?;
    page.wait_for_timeout(180).await;
    Ok(())
}

pub async fn screenshot(page: &Arc<Page>, path: &Path) -> Result<Vec<u8>> {
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    let bytes = page
        .screenshot()
        .options(ScreenshotOptions {
            path: Some(path.to_path_buf()),
            ..ScreenshotOptions::default()
        })
        .await?;
    Ok(bytes)
}

pub fn rich_state() -> Value {
    serde_json::from_str(
        &std::fs::read_to_string(repository_root().join("tests/ui/fixtures/rich.json"))
            .expect("rich fixture"),
    )
    .expect("rich state JSON")
}
