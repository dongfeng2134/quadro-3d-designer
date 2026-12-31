use std::{collections::BTreeMap, sync::Arc};

use anyhow::{Context, Result, bail};
use ferridriver::Page;
use image::{DynamicImage, Rgb, RgbImage};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::common::{
    DESKTOP, Engine, MOBILE, PageOptions, open_session, repository_root, screenshot,
};

#[derive(Deserialize)]
struct Manifest {
    #[serde(rename = "storageKey")]
    storage_key: String,
    viewports: BTreeMap<String, Viewport>,
    fixtures: BTreeMap<String, Fixture>,
    scenarios: Vec<Scenario>,
}

#[derive(Deserialize)]
struct Viewport {
    width: i64,
    height: i64,
}

#[derive(Deserialize)]
struct Fixture {
    kind: String,
    path: Option<String>,
}

#[derive(Deserialize)]
struct Scenario {
    id: String,
    viewport: String,
    fixture: String,
    file: String,
    #[serde(default = "default_threshold")]
    threshold: f64,
    #[serde(rename = "maxMismatchPercent")]
    max_mismatch_percent: f64,
    #[serde(default)]
    regions: BTreeMap<String, [u32; 4]>,
    #[serde(rename = "regionMismatchMaximums", default)]
    region_maximums: BTreeMap<String, f64>,
    #[serde(default)]
    expected: Value,
}

fn default_threshold() -> f64 {
    0.02
}

#[derive(Deserialize, Serialize)]
struct Probe {
    title: String,
    #[serde(rename = "buttonCount")]
    button_count: usize,
    #[serde(rename = "a11yInteractiveCount")]
    a11y_interactive_count: usize,
    saved: Value,
    #[serde(rename = "testState")]
    test_state: Value,
}

fn fixture_state(fixture: &Fixture) -> Result<Option<Value>> {
    match fixture.kind.as_str() {
        "empty" => Ok(None),
        "json" => {
            let path =
                repository_root().join(fixture.path.as_deref().context("json fixture path")?);
            Ok(Some(serde_json::from_str(
                &std::fs::read_to_string(path).context("read JSON fixture")?,
            )?))
        }
        "saved-json" => {
            let path =
                repository_root().join(fixture.path.as_deref().context("saved-json fixture path")?);
            let baseline: Value = serde_json::from_str(
                &std::fs::read_to_string(path).context("read saved fixture")?,
            )?;
            Ok(Some(
                baseline
                    .get("saved")
                    .cloned()
                    .context("saved fixture has no saved state")?,
            ))
        }
        other => bail!("unsupported fixture kind {other}"),
    }
}

fn validate_state(scenario: &Scenario, probe: &Probe) -> Vec<String> {
    let mut failures = Vec::new();
    if let Some(expected) = scenario
        .expected
        .get("titleContains")
        .and_then(Value::as_str)
        && !probe.title.contains(expected)
    {
        failures.push(format!("title does not contain {expected:?}"));
    }
    if let Some(expected) = scenario.expected.get("buttonCount").and_then(Value::as_u64)
        && probe.button_count != expected as usize
    {
        failures.push(format!(
            "button count: expected {expected}, got {}",
            probe.button_count
        ));
    }
    if let Some(expected) = scenario
        .expected
        .get("minimumA11yInteractiveCount")
        .and_then(Value::as_u64)
        && probe.button_count.max(probe.a11y_interactive_count) < expected as usize
    {
        failures.push(format!(
            "accessible interactive count: expected at least {expected}, got {}",
            probe.button_count.max(probe.a11y_interactive_count)
        ));
    }
    if let Some(counts) = scenario.expected.get("counts").and_then(Value::as_object) {
        let design = probe
            .saved
            .get("design")
            .or_else(|| probe.test_state.get("design"));
        for (name, expected) in counts {
            let actual = design
                .and_then(|design| design.get(name))
                .and_then(Value::as_array)
                .map(Vec::len);
            if actual != expected.as_u64().map(|value| value as usize) {
                failures.push(format!(
                    "{name}: expected {}, got {actual:?}",
                    expected.as_u64().unwrap_or_default()
                ));
            }
        }
    }
    failures
}

async fn probe(page: &Arc<Page>, storage_key: &str) -> Result<Probe> {
    let probe = page
        .eval_with::<Value>(
            "(storageKey) => {
              const raw = localStorage.getItem(storageKey);
              let saved = null;
              try { saved = raw ? JSON.parse(raw) : null; } catch {}
              return {
                title: document.title,
                buttonCount: document.querySelectorAll('button').length,
                a11yInteractiveCount: document.querySelectorAll(
                  '#quadro-a11y button, #quadro-a11y input, #quadro-a11y [role=\"button\"]'
                ).length,
                saved,
                testState: window.__QUADRO_TEST_STATE__ ?? null,
              };
            }",
            &storage_key,
        )
        .await?;
    serde_json::from_value(probe).context("decode state probe")
}

fn rgb8(path: &std::path::Path) -> Result<RgbImage> {
    match image::open(path).with_context(|| format!("open {}", path.display()))? {
        DynamicImage::ImageRgb8(image) => Ok(image),
        image => Ok(image.to_rgb8()),
    }
}

pub(crate) fn image_diff(
    baseline_path: &std::path::Path,
    actual_path: &std::path::Path,
    diff_path: &std::path::Path,
    threshold: f64,
    regions: &BTreeMap<String, [u32; 4]>,
) -> Result<(f64, BTreeMap<String, f64>)> {
    let baseline = rgb8(baseline_path)?;
    let actual = rgb8(actual_path)?;
    if baseline.dimensions() != actual.dimensions() {
        bail!("screenshot dimensions differ");
    }
    let cutoff = (threshold.clamp(0.0, 1.0) * 255.0).round() as u8;
    let mut diff_image = RgbImage::new(baseline.width(), baseline.height());
    let mut total = 0_u64;
    for (x, y, before) in baseline.enumerate_pixels() {
        let after = *actual.get_pixel(x, y);
        let delta = before
            .0
            .iter()
            .zip(after.0)
            .map(|(left, right)| left.abs_diff(right))
            .max()
            .unwrap_or_default();
        let differs = delta > cutoff;
        if differs {
            total += 1;
        }
        let dimmed = Rgb(before
            .0
            .map(|channel| (u16::from(channel) * 72 / 255) as u8));
        diff_image.put_pixel(x, y, if differs { Rgb([255, 64, 64]) } else { dimmed });
    }
    if let Some(parent) = diff_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    diff_image.save(diff_path)?;
    let total_pixels = u64::from(baseline.width()) * u64::from(baseline.height());
    let percent = if total_pixels == 0 {
        0.0
    } else {
        total as f64 / total_pixels as f64 * 100.0
    };
    let mut region_results = BTreeMap::new();
    for (name, [left, top, right, bottom]) in regions {
        let mut differing = 0_u64;
        for y in *top..(*bottom).min(baseline.height()) {
            for x in *left..(*right).min(baseline.width()) {
                let before = baseline.get_pixel(x, y);
                let after = actual.get_pixel(x, y);
                let delta = before
                    .0
                    .iter()
                    .zip(after.0)
                    .map(|(left, right)| left.abs_diff(right))
                    .max()
                    .unwrap_or_default();
                if delta > cutoff {
                    differing += 1;
                }
            }
        }
        let region_pixels =
            u64::from(right - left).max(1) * u64::from(bottom.saturating_sub(*top)).max(1);
        region_results.insert(
            name.clone(),
            differing as f64 / region_pixels as f64 * 100.0,
        );
    }
    Ok((percent, region_results))
}

pub async fn run(url: &str) -> Result<()> {
    let root = repository_root();
    let manifest: Manifest = serde_json::from_str(&std::fs::read_to_string(
        root.join("tests/ui/manifest.json"),
    )?)?;
    let baseline_dir = root.join("tests/ui/baseline");
    let output_dir = root.join("tests/ui/actual-rust");
    std::fs::create_dir_all(&output_dir)?;
    let mut reports = Vec::new();
    let mut all_pass = true;

    for scenario in &manifest.scenarios {
        let viewport = &manifest.viewports[&scenario.viewport];
        let fixture = &manifest.fixtures[&scenario.fixture];
        let saved = fixture_state(fixture)?;
        let session = open_session(
            Engine::Chromium,
            url,
            PageOptions {
                viewport: if (viewport.width, viewport.height) == MOBILE {
                    MOBILE
                } else {
                    DESKTOP
                },
                language: "zh",
                ..PageOptions::default()
            },
            saved.as_ref(),
        )
        .await?;
        let actual_path = output_dir.join(&scenario.file);
        screenshot(&session.page, &actual_path).await?;
        let probe = probe(&session.page, &manifest.storage_key).await?;
        std::fs::write(
            output_dir.join(format!("{}.state.json", scenario.id)),
            format!("{}\n", serde_json::to_string_pretty(&json!(&probe))?),
        )?;
        let aria: String = session
            .page
            .eval("document.getElementById('quadro-a11y')?.textContent ?? ''")
            .await?;
        std::fs::write(
            output_dir.join(format!("{}.aria.txt", scenario.id)),
            format!("{aria}\n"),
        )?;
        let baseline_path = baseline_dir.join(&scenario.file);
        let diff_path = output_dir.join(format!("{}.diff.png", scenario.id));
        let (mismatch, regions) = image_diff(
            &baseline_path,
            &actual_path,
            &diff_path,
            scenario.threshold,
            &scenario.regions,
        )?;
        let mut failures = validate_state(scenario, &probe);
        if mismatch > scenario.max_mismatch_percent {
            failures.push(format!(
                "pixel mismatch {mismatch:.4}% exceeds {:.4}%",
                scenario.max_mismatch_percent
            ));
        }
        for (name, value) in &regions {
            if let Some(maximum) = scenario.region_maximums.get(name)
                && value > maximum
            {
                failures.push(format!("{name} mismatch {value:.4}% exceeds {maximum:.4}%"));
            }
        }
        let pass = failures.is_empty();
        all_pass &= pass;
        println!(
            "{} {} mismatch={:.4}%",
            if pass { "PASS" } else { "FAIL" },
            scenario.id,
            mismatch
        );
        for failure in &failures {
            println!("  - {failure}");
        }
        reports.push(json!({
            "id": scenario.id,
            "pass": pass,
            "failures": failures,
            "mismatchPercent": mismatch,
            "regions": regions,
        }));
        session.close().await?;
    }
    std::fs::write(
        output_dir.join("report.json"),
        format!(
            "{}\n",
            serde_json::to_string_pretty(&json!({
                "pass": all_pass,
                "scenarios": reports,
            }))?
        ),
    )?;
    if !all_pass {
        bail!("visual parity failed");
    }
    Ok(())
}
