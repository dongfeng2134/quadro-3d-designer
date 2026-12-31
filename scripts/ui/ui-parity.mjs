#!/usr/bin/env node

import { spawnSync } from 'node:child_process'
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { chromium } from '@playwright/test'

const repoRoot = resolve(dirname(fileURLToPath(import.meta.url)), '../..')
const manifest = JSON.parse(
  readFileSync(resolve(repoRoot, 'tests/ui/manifest.json'), 'utf8'),
)

function parseArgs(argv) {
  const [mode = 'compare', ...rest] = argv
  const options = {
    mode,
    url: 'http://127.0.0.1:5173',
    baseline: 'tests/ui/baseline',
    out: 'tests/ui/actual-rust',
    scenario: null,
  }
  for (let index = 0; index < rest.length; index++) {
    const key = rest[index]
    const value = rest[index + 1]
    if (!key.startsWith('--')) throw new Error(`invalid argument: ${key}`)
    const name = key.slice(2)
    if (!(name in options)) throw new Error(`unknown option: ${key}`)
    if (value === undefined) throw new Error(`missing value for ${key}`)
    options[name] = value
    index++
  }
  if (!['capture', 'compare'].includes(options.mode)) {
    throw new Error('mode must be capture or compare')
  }
  return options
}

async function waitForHttp(url, timeoutMs = 15000) {
  const deadline = Date.now() + timeoutMs
  let lastError
  while (Date.now() < deadline) {
    try {
      const response = await fetch(url)
      if (response.ok) return
      lastError = new Error(`HTTP ${response.status}`)
    } catch (error) {
      lastError = error
    }
    await new Promise(resolveDelay => setTimeout(resolveDelay, 100))
  }
  throw new Error(`server did not become ready at ${url}: ${lastError?.message ?? 'timeout'}`)
}

function fixtureState(fixture) {
  if (fixture.kind === 'empty') return null
  const raw = readFileSync(resolve(repoRoot, fixture.path), 'utf8')
  if (fixture.kind === 'json') return raw
  if (fixture.kind === 'saved-json') {
    const saved = JSON.parse(raw).saved
    if (!saved) throw new Error(`${fixture.path} does not contain a saved state`)
    return JSON.stringify(saved)
  }
  throw new Error(`unsupported fixture kind: ${fixture.kind}`)
}

function scenarioDirectory(root) {
  const absolute = resolve(repoRoot, root)
  mkdirSync(absolute, { recursive: true })
  return absolute
}

async function stateProbe(page) {
  return page.evaluate(() => {
    const raw = localStorage.getItem('quadro-autosave')
    let saved = null
    try {
      saved = raw ? JSON.parse(raw) : null
    } catch {
      saved = null
    }
    return {
      title: document.title,
      viewport: { width: innerWidth, height: innerHeight },
      canvasCount: document.querySelectorAll('canvas').length,
      buttonCount: document.querySelectorAll('button').length,
      a11yInteractiveCount: document.querySelectorAll(
        '#quadro-a11y button, #quadro-a11y input, #quadro-a11y [role="button"]',
      ).length,
      bodyScroll: {
        width: document.body.scrollWidth,
        height: document.body.scrollHeight,
      },
      saved,
      testState: window.__QUADRO_TEST_STATE__ ?? null,
    }
  })
}

function validateState(scenario, state) {
  const failures = []
  const expected = scenario.expected ?? {}
  if (expected.titleContains && !state.title.includes(expected.titleContains)) {
    failures.push(`title does not contain ${JSON.stringify(expected.titleContains)}`)
  }
  if (expected.buttonCount !== undefined && state.buttonCount !== expected.buttonCount) {
    failures.push(`button count: expected ${expected.buttonCount}, got ${state.buttonCount}`)
  }
  if (
    expected.minimumA11yInteractiveCount !== undefined
    && Math.max(state.buttonCount, state.a11yInteractiveCount)
      < expected.minimumA11yInteractiveCount
  ) {
    failures.push(
      `accessible interactive count: expected at least ${expected.minimumA11yInteractiveCount}, `
      + `got ${Math.max(state.buttonCount, state.a11yInteractiveCount)}`,
    )
  }
  const design = state.saved?.design ?? state.testState?.design
  if (expected.counts) {
    for (const [collection, count] of Object.entries(expected.counts)) {
      if (!design || design[collection]?.length !== count) {
        failures.push(
          `${collection}: expected ${count}, got ${design?.[collection]?.length ?? 'missing'}`,
        )
      }
    }
  }
  return failures
}

async function captureScenario(browser, url, scenario, outDir) {
  const viewport = manifest.viewports[scenario.viewport]
  if (!viewport) throw new Error(`unknown viewport: ${scenario.viewport}`)
  const fixture = manifest.fixtures[scenario.fixture]
  if (!fixture) throw new Error(`unknown fixture: ${scenario.fixture}`)
  const saved = fixtureState(fixture)

  console.log(`[ui] ${scenario.id}: open ${viewport.width}x${viewport.height}`)
  const context = await browser.newContext({ viewport })
  const page = await context.newPage()
  const errors = []
  page.on('pageerror', error => errors.push(error.message))
  await page.addInitScript(({ saved, key }) => {
    localStorage.setItem('quadro-lang', 'zh')
    if (saved === null) localStorage.removeItem(key)
    else localStorage.setItem(key, saved)
  }, { saved, key: manifest.storageKey })
  await page.goto(url)
  await page.waitForFunction(() => window.__QUADRO_TEST_STATE__?.controls?.viewport, {
    timeout: 30000,
  })
  await page.waitForFunction(() => {
    const app = window.__QUADRO_TEST_STATE__
    const viewport = app.controls.viewport
    const signature = [
      viewport.left,
      viewport.top,
      viewport.right,
      viewport.bottom,
      app.pixelsPerPoint,
    ].join('|')
    if (window.__QUADRO_STABLE_VIEWPORT__ === signature) return true
    window.__QUADRO_STABLE_VIEWPORT__ = signature
    return false
  }, null, { polling: 100, timeout: 30000 })
  await page.waitForTimeout(300)

  const screenshot = resolve(outDir, scenario.file)
  await page.screenshot({ path: screenshot })
  const state = await stateProbe(page)
  writeFileSync(
    resolve(outDir, `${scenario.id}.state.json`),
    `${JSON.stringify(state, null, 2)}\n`,
  )
  let aria = ''
  try {
    aria = await page.locator('body').ariaSnapshot()
  } catch {
    aria = await page.locator('#quadro-a11y').innerText().catch(() => '')
  }
  writeFileSync(resolve(outDir, `${scenario.id}.aria.txt`), `${aria}\n`)
  const failures = validateState(scenario, state)
  if (errors.length > 0) failures.push(`page errors: ${errors.join('; ')}`)
  await context.close()
  return { scenario, screenshot, state, failures }
}

function compareScenario(scenario, capture, baselineDir, outDir) {
  const baseline = resolve(baselineDir, scenario.file)
  if (!existsSync(baseline)) {
    return {
      id: scenario.id,
      pass: false,
      failures: [`baseline screenshot is missing: ${baseline}`],
    }
  }
  const diffPath = resolve(outDir, `${scenario.id}.diff.png`)
  const result = spawnSync(
    process.env.PYTHON ?? 'python',
    [
      resolve(repoRoot, 'scripts/ui/image_diff.py'),
      baseline,
      capture.screenshot,
      diffPath,
      '--threshold',
      String(scenario.threshold ?? 0.02),
      '--regions-json',
      JSON.stringify(scenario.regions ?? {}),
    ],
    {
      cwd: repoRoot,
      encoding: 'utf8',
      maxBuffer: 4 * 1024 * 1024,
    },
  )
  if (result.error) throw result.error
  if (result.status !== 0) {
    throw new Error(`image comparison failed:\n${result.stdout}\n${result.stderr}`)
  }
  const diff = JSON.parse(result.stdout)
  const mismatchPercent = Number(diff.mismatchPercentage ?? 0)
  const failures = [...capture.failures]
  if (diff.dimensionMismatch) failures.push('screenshot dimensions differ')
  if (mismatchPercent > scenario.maxMismatchPercent) {
    failures.push(
      `pixel mismatch ${mismatchPercent.toFixed(4)}% `
      + `exceeds ${scenario.maxMismatchPercent}%`,
    )
  }
  const regionMismatches = {}
  for (const [name, region] of Object.entries(diff.regions ?? {})) {
    const budget = scenario.regionMismatchMaximums?.[name]
    regionMismatches[name] = region.mismatchPercentage
    if (budget !== undefined && region.mismatchPercentage > budget) {
      failures.push(
        `${name} mismatch ${region.mismatchPercentage.toFixed(4)}% exceeds ${budget}%`,
      )
    }
  }
  return {
    id: scenario.id,
    pass: failures.length === 0,
    failures,
    mismatchPercent,
    differentPixels: diff.differentPixels ?? null,
    totalPixels: diff.totalPixels ?? null,
    regionMismatches,
    diffPath,
  }
}

const options = parseArgs(process.argv.slice(2))
const scenarios = options.scenario
  ? manifest.scenarios.filter(scenario => scenario.id === options.scenario)
  : manifest.scenarios
if (scenarios.length === 0) throw new Error(`unknown scenario: ${options.scenario}`)

const outDir = scenarioDirectory(options.out)
const baselineDir = scenarioDirectory(options.baseline)
await waitForHttp(options.url)
// The new headless Chromium mode exposes the same WebGPU backend as the
// committed reference captures. The legacy headless shell silently falls back
// to WebGL and changes grid edge coverage.
const browser = await chromium.launch({ headless: true, channel: 'chromium' })
const results = []
try {
  for (const scenario of scenarios) {
    const capture = await captureScenario(browser, options.url, scenario, outDir)
    results.push(
      options.mode === 'capture'
        ? {
            id: scenario.id,
            pass: capture.failures.length === 0,
            failures: capture.failures,
            screenshot: capture.screenshot,
          }
        : compareScenario(scenario, capture, baselineDir, outDir),
    )
  }
} finally {
  await browser.close()
}

const report = {
  schema: 'quadro-ui-parity-report@1',
  mode: options.mode,
  url: options.url,
  generatedAt: new Date().toISOString(),
  scenarios: results,
  pass: results.every(result => result.pass),
}
writeFileSync(
  resolve(outDir, 'report.json'),
  `${JSON.stringify(report, null, 2)}\n`,
)

for (const result of results) {
  const detail = result.mismatchPercent === undefined
    ? ''
    : ` mismatch=${result.mismatchPercent.toFixed(4)}%`
  console.log(`${result.pass ? 'PASS' : 'FAIL'} ${result.id}${detail}`)
  for (const failure of result.failures) console.log(`  - ${failure}`)
}

process.exitCode = report.pass ? 0 : 1
