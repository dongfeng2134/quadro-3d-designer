use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail, ensure};
use chromiumoxide::{
    Browser, Command, Method,
    browser::BrowserConfig,
    cdp::browser_protocol::input::{DispatchTouchEventType, TouchPoint},
    handler::viewport::Viewport,
    page::ScreenshotParams,
    types::MethodId,
};
use futures::StreamExt;
use serde::Serialize;
use serde_json::{Value, json};

use crate::{
    common::{MOBILE, Point, Rect, repository_root},
    math::project_qdf,
};

fn touch_design() -> Value {
    json!({
        "design": {
            "tubes": [
                {"id":"t_a","colorId":4,"color":"blue","position":[-350,0,0],"direction":[4,0,0,0],"length":15,"visible":true},
                {"id":"t_b","colorId":2,"color":"red","position":[300,200,350],"direction":[0,0,4,0],"length":15,"visible":true}
            ],
            "connectors": [
                {"id":"c_a1","type":1,"position":[-350,0,0],"direction":[4,0,0,0],"visible":true,"bitmask":4095,"id1":0,"id2":0},
                {"id":"c_a2","type":1,"position":[-150,0,0],"direction":[4,0,0,0],"visible":true,"bitmask":4095,"id1":0,"id2":0},
                {"id":"c_b1","type":1,"position":[300,200,350],"direction":[4,0,0,0],"visible":true,"bitmask":4095,"id1":0,"id2":0},
                {"id":"c_b2","type":1,"position":[300,200,550],"direction":[4,0,0,0],"visible":true,"bitmask":4095,"id1":0,"id2":0}
            ],
            "panels":[],"slides":[],"corners":[],"bridges":[]
        },
        "selectedColor":"random",
        "selectedLength":35
    })
}

fn browser_binary() -> Result<PathBuf> {
    for variable in ["QUADRO_CHROMIUM", "CHROMIUM_PATH"] {
        if let Ok(path) = std::env::var(variable)
            && PathBuf::from(&path).is_file()
        {
            return Ok(PathBuf::from(path));
        }
    }
    for variable in ["PROGRAMFILES", "PROGRAMFILES(X86)"] {
        if let Some(root) = std::env::var_os(variable) {
            for relative in [
                "Google/Chrome/Application/chrome.exe",
                "Microsoft/Edge/Application/msedge.exe",
            ] {
                let path = PathBuf::from(&root).join(relative);
                if path.is_file() {
                    return Ok(path);
                }
            }
        }
    }

    let candidates: &[PathBuf] = if cfg!(windows) {
        &[
            PathBuf::from(r"C:\Program Files\Google\Chrome\Application\chrome.exe"),
            PathBuf::from(r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe"),
            PathBuf::from(r"C:\Program Files\Microsoft\Edge\Application\msedge.exe"),
            PathBuf::from(r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"),
        ]
    } else if cfg!(target_os = "macos") {
        &[
            PathBuf::from("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"),
            PathBuf::from("/Applications/Chromium.app/Contents/MacOS/Chromium"),
        ]
    } else {
        &[
            PathBuf::from("/usr/bin/google-chrome"),
            PathBuf::from("/usr/bin/google-chrome-stable"),
            PathBuf::from("/usr/bin/chromium"),
            PathBuf::from("/usr/bin/chromium-browser"),
        ]
    };
    if let Some(path) = candidates.iter().find(|path| path.is_file()) {
        return Ok(path.clone());
    }

    if let Some(path) = ferridriver::install::BrowserInstaller::new().find_installed_chromium() {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Ok(path);
        }
    }

    bail!("Chromium executable not found; install it with ferridriver or set QUADRO_CHROMIUM")
}

async fn state(page: &chromiumoxide::Page) -> Result<Value> {
    page.evaluate("window.__QUADRO_TEST_STATE__")
        .await?
        .into_value()
        .context("decode test state")
}

async fn wait_state(
    page: &chromiumoxide::Page,
    timeout_ms: u64,
    predicate: impl Fn(&Value) -> bool,
) -> Result<Value> {
    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    loop {
        if let Ok(current) = state(page).await
            && predicate(&current)
        {
            return Ok(current);
        }
        if Instant::now() >= deadline {
            anyhow::bail!("timed out waiting for touch state");
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

async fn touch_event(
    page: &chromiumoxide::Page,
    kind: DispatchTouchEventType,
    point: Option<Point>,
) -> Result<()> {
    let label = kind.as_ref().to_owned();
    let points: Vec<TouchPoint> = point
        .map(|point| {
            TouchPoint::builder()
                .x(point.x)
                .y(point.y)
                .id(1)
                .build()
                .map_err(anyhow::Error::msg)
        })
        .transpose()?
        .into_iter()
        .collect();
    let command = TouchCommand {
        kind,
        touch_points: points,
    };
    page.execute(command)
        .await
        .with_context(|| format!("dispatch {label}"))?;
    Ok(())
}

#[derive(Serialize)]
struct TouchCommand {
    #[serde(rename = "type")]
    kind: DispatchTouchEventType,
    #[serde(rename = "touchPoints")]
    touch_points: Vec<TouchPoint>,
}

impl Method for TouchCommand {
    fn identifier(&self) -> MethodId {
        "Input.dispatchTouchEvent".into()
    }
}

impl Command for TouchCommand {
    type Response = Value;
}

async fn touch_tap(page: &chromiumoxide::Page, point: Point) -> Result<()> {
    touch_event(page, DispatchTouchEventType::TouchStart, Some(point)).await?;
    tokio::time::sleep(Duration::from_millis(40)).await;
    touch_event(page, DispatchTouchEventType::TouchEnd, None).await?;
    tokio::time::sleep(Duration::from_millis(180)).await;
    Ok(())
}

async fn touch_drag(page: &chromiumoxide::Page, from: Point, to: Point, steps: u32) -> Result<()> {
    touch_event(page, DispatchTouchEventType::TouchStart, Some(from)).await?;
    for step in 1..=steps {
        let fraction = f64::from(step) / f64::from(steps);
        touch_event(
            page,
            DispatchTouchEventType::TouchMove,
            Some(Point {
                x: from.x + (to.x - from.x) * fraction,
                y: from.y + (to.y - from.y) * fraction,
            }),
        )
        .await?;
    }
    touch_event(page, DispatchTouchEventType::TouchEnd, None).await?;
    tokio::time::sleep(Duration::from_millis(180)).await;
    Ok(())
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

fn bounds_for(viewport: &Rect, points: &[[f64; 3]], margin: f64) -> Rect {
    let projected = points
        .iter()
        .map(|point| project_qdf(viewport, *point))
        .collect::<Vec<_>>();
    let min_x = projected
        .iter()
        .map(|point| point.x)
        .fold(f64::INFINITY, f64::min);
    let max_x = projected
        .iter()
        .map(|point| point.x)
        .fold(f64::NEG_INFINITY, f64::max);
    let min_y = projected
        .iter()
        .map(|point| point.y)
        .fold(f64::INFINITY, f64::min);
    let max_y = projected
        .iter()
        .map(|point| point.y)
        .fold(f64::NEG_INFINITY, f64::max);
    Rect {
        left: viewport.left.max(min_x - margin),
        top: viewport.top.max(min_y - margin),
        right: viewport.right.min(max_x + margin),
        bottom: viewport.bottom.min(max_y + margin),
    }
}

pub async fn run(url: &str) -> Result<()> {
    let executable = browser_binary()?;
    let config = BrowserConfig::builder()
        .chrome_executable(executable)
        .new_headless_mode()
        .viewport(Viewport {
            width: MOBILE.0 as u32,
            height: MOBILE.1 as u32,
            device_scale_factor: Some(3.0),
            emulating_mobile: true,
            is_landscape: false,
            has_touch: true,
        })
        .build()
        .map_err(anyhow::Error::msg)?;
    let (mut browser, mut handler) = Browser::launch(config).await?;
    let handler_task = tokio::spawn(async move { while handler.next().await.is_some() {} });
    let page = browser.new_page("about:blank").await?;
    let saved = touch_design();
    page.goto(url).await?;
    page.evaluate_expression(format!(
        "(() => {{
          localStorage.setItem('quadro-lang', 'en');
          localStorage.setItem('quadro-autosave', JSON.stringify({saved}));
        }})()"
    ))
    .await?;
    page.reload().await?;
    wait_state(&page, 30_000, |state| {
        state.pointer("/controls/viewport:box-select").is_some()
    })
    .await?;
    let mut current = state(&page).await?;
    ensure!(current["touchSelectionMode"] == false);
    let viewport: Rect = serde_json::from_value(current["controls"]["viewport"].clone())?;
    let box_rect: Rect =
        serde_json::from_value(current["controls"]["viewport:box-select"].clone())?;
    touch_tap(
        &page,
        Point {
            x: (box_rect.left + box_rect.right) / 2.0,
            y: (box_rect.top + box_rect.bottom) / 2.0,
        },
    )
    .await?;
    wait_state(&page, 4000, |state| state["touchSelectionMode"] == true).await?;

    let groups = [
        [[-350.0, 0.0, 0.0], [-250.0, 0.0, 0.0], [-150.0, 0.0, 0.0]],
        [
            [300.0, 200.0, 350.0],
            [300.0, 200.0, 450.0],
            [300.0, 200.0, 550.0],
        ],
    ];
    for (index, group) in groups.iter().enumerate() {
        let bounds = bounds_for(&viewport, group, 10.0);
        let (from, to) = if index == 0 {
            (
                Point {
                    x: bounds.left,
                    y: bounds.top,
                },
                Point {
                    x: bounds.right,
                    y: bounds.bottom,
                },
            )
        } else {
            (
                Point {
                    x: bounds.right,
                    y: bounds.bottom,
                },
                Point {
                    x: bounds.left,
                    y: bounds.top,
                },
            )
        };
        touch_drag(&page, from, to, 6).await?;
        current = state(&page).await?;
        ensure!(
            current["selectedIds"].as_array().map(Vec::len) == Some((index + 1) * 3),
            "selection after box {}: {}",
            index + 1,
            current["selectedIds"]
        );
    }

    let center_qdf = [-25.0, 100.0, 275.0];
    let center = project_qdf(&viewport, center_qdf);
    let axis = normalized(
        center,
        project_qdf(
            &viewport,
            [center_qdf[0], center_qdf[1] + 450.0, center_qdf[2]],
        ),
    );
    let before = current["design"]["tubes"][0]["position"][1]
        .as_f64()
        .unwrap();
    touch_drag(
        &page,
        Point {
            x: center.x + axis.x * 24.0,
            y: center.y + axis.y * 24.0,
        },
        Point {
            x: center.x + axis.x * 64.0,
            y: center.y + axis.y * 64.0,
        },
        6,
    )
    .await?;
    current = state(&page).await?;
    let delta_y = current["design"]["tubes"][0]["position"][1]
        .as_f64()
        .unwrap()
        - before;
    ensure!(delta_y != 0.0);
    ensure!(delta_y % 100.0 == 0.0);
    ensure!(current["selectedIds"].as_array().map(Vec::len) == Some(6));
    let screenshot_path = repository_root().join("tests/ui/actual-rust-touch.png");
    let screenshot = page.screenshot(ScreenshotParams::builder().build()).await?;
    tokio::fs::write(screenshot_path, screenshot).await?;
    browser.close().await?;
    let _ = handler_task.await;
    println!("Rust browser touch selection/gizmo: PASS");
    Ok(())
}
