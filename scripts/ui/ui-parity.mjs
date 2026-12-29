#!/usr/bin/env node

import { spawn, spawnSync } from 'node:child_process'
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const repoRoot = resolve(dirname(fileURLToPath(import.meta.url)), '../..')
const manifestPath = resolve(repoRoot, 'tests/ui/manifest.json')
const manifest = JSON.parse(readFileSync(manifestPath, 'utf8'))

function parseArgs(argv) {
  const [mode = 'compare', ...rest] = argv
  const options = {
    mode,
    url: 'http://127.0.0.1:5173',
    baseline: 'tests/ui/baseline',
    out: 'tests/ui/actual',
    scenario: null,
    session: `quadro-ui-${process.pid}`,
    serve: false,
  }
  for (let index = 0; index < rest.length; index++) {
    const key = rest[index]
    const value = rest[index + 1]
    if (!key.startsWith('--')) throw new Error(`invalid argument: ${key}`)
    const name = key.slice(2)
    if (!(name in options)) throw new Error(`unknown option: ${key}`)
    const flag = ['serve'].includes(name)
    if (flag) {
      options[name] = true
    } else {
      if (value === undefined) throw new Error(`missing value for ${key}`)
      options[name] = value
      index++
    }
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
    await new Promise((resolveDelay) => setTimeout(resolveDelay, 200))
  }
  throw new Error(`server did not become ready at ${url}: ${lastError?.message ?? 'timeout'}`)
}

function agentBinary() {
  if (process.platform !== 'win32') return 'agent-browser'
  const packageRoot = join(process.env.APPDATA ?? '', 'npm', 'node_modules', 'agent-browser', 'bin')
  for (const name of ['agent-browser-win32-x64.exe', 'agent-browser-win32-arm64.exe']) {
    const candidate = join(packageRoot, name)
    if (existsSync(candidate)) return candidate
  }
  throw new Error('agent-browser native executable not found; install or repair agent-browser')
}

function runAgent(session, args, { allowFailure = false, input = undefined } = {}) {
  const result = spawnSync(agentBinary(), ['--session', session, ...args], {
    cwd: repoRoot,
    encoding: 'utf8',
    input,
    maxBuffer: 16 * 1024 * 1024,
  })
  if (result.error) throw result.error
  if (result.status !== 0 && !allowFailure) {
    throw new Error(
      `agent-browser ${args.join(' ')} failed (${result.status})\n${result.stdout}\n${result.stderr}`,
    )
  }
  return result
}

function runAgentQuiet(session, args, { allowFailure = false } = {}) {
  const result = spawnSync(agentBinary(), ['--session', session, ...args], {
    cwd: repoRoot,
    stdio: 'ignore',
  })
  if (result.error) throw result.error
  if (result.status !== 0 && !allowFailure) {
    throw new Error(`agent-browser ${args.join(' ')} failed (${result.status})`)
  }
  return result
}

function agentJson(session, args) {
  const result = runAgent(session, ['--json', ...args])
  const parsed = JSON.parse(result.stdout)
  if (!parsed.success) {
    throw new Error(parsed.error?.message ?? `agent-browser failed: ${args.join(' ')}`)
  }
  return parsed.data
}

function fixtureState(fixture) {
  if (fixture.kind === 'empty') return null
  if (fixture.kind === 'json') {
    return readFileSync(resolve(repoRoot, fixture.path), 'utf8')
  }
  if (fixture.kind !== 'qdf') {
    throw new Error(`unsupported fixture kind: ${fixture.kind}`)
  }
  const fixturePath = resolve(repoRoot, fixture.path)
  const source = `
    import { readFileSync } from 'node:fs';
    import { parseQDF } from './src/utils/qdfParser.ts';
    const design = parseQDF(readFileSync(process.argv[1], 'utf8'));
    process.stdout.write(JSON.stringify({
      design,
      selectedColor: 'random',
      selectedLength: 35
    }));
  `
  const result = spawnSync(
    process.execPath,
    ['--import', 'tsx', '--input-type=module', '--eval', source, fixturePath],
    {
      cwd: repoRoot,
      encoding: 'utf8',
      maxBuffer: 8 * 1024 * 1024,
    },
  )
  if (result.error) throw result.error
  if (result.status !== 0) {
    throw new Error(`fixture conversion failed:\n${result.stdout}\n${result.stderr}`)
  }
  return result.stdout
}

function loadStorage(session, fixture) {
  runAgentQuiet(session, ['storage', 'local', 'clear'])
  const state = fixtureState(fixture)
  if (state !== null) {
    const chunkSize = 3000
    const chunks = []
    for (let at = 0; at < state.length; at += chunkSize) {
      chunks.push(state.slice(at, at + chunkSize))
    }
    for (const [index, chunk] of chunks.entries()) {
      runAgentQuiet(session, [
        'eval',
        `localStorage.setItem('__quadro_fixture_${index}', ${JSON.stringify(chunk)})`,
      ])
    }
    runAgentQuiet(session, [
      'eval',
      `(() => {
        let value = '';
        for (let i = 0; i < ${chunks.length}; i++) {
          value += localStorage.getItem('__quadro_fixture_' + i) || '';
          localStorage.removeItem('__quadro_fixture_' + i);
        }
        localStorage.setItem(${JSON.stringify(manifest.storageKey)}, value);
        return value.length;
      })()`,
    ])
  }
  runAgentQuiet(session, ['eval', "location.reload(); 'reloaded'"])
  waitForApp(session)
}

function waitForApp(session, timeoutMs = 15000) {
  const deadline = Date.now() + timeoutMs
  while (Date.now() < deadline) {
    const state = agentJson(session, [
      'eval',
      `({
        ready: document.readyState,
        canvas: document.querySelectorAll('canvas').length,
        saved: localStorage.getItem(${JSON.stringify(manifest.storageKey)}) !== null,
        testState: window.__QUADRO_TEST_STATE__ !== undefined
      })`,
    ]).result
    if (state.ready === 'complete' && state.canvas > 0 && (state.saved || state.testState)) {
      return
    }
    runAgentQuiet(session, ['wait', '250'])
  }
  throw new Error('application did not become ready: canvas and persisted/test state were not found')
}

function stateProbe(session) {
  const script = `(() => {
    const raw = localStorage.getItem(${JSON.stringify(manifest.storageKey)});
    let saved = null;
    try { saved = raw ? JSON.parse(raw) : null; } catch { saved = null; }
    return {
      title: document.title,
      viewport: { width: innerWidth, height: innerHeight },
      canvasCount: document.querySelectorAll('canvas').length,
      buttonCount: document.querySelectorAll('button').length,
      a11yInteractiveCount: document.querySelectorAll(
        '#quadro-a11y button, #quadro-a11y input, #quadro-a11y [role="button"]'
      ).length,
      bodyScroll: {
        width: document.body.scrollWidth,
        height: document.body.scrollHeight
      },
      saved,
      testState: window.__QUADRO_TEST_STATE__ ?? null
    };
  })()`
  return agentJson(session, ['eval', script]).result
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
    && Math.max(state.buttonCount, state.a11yInteractiveCount) < expected.minimumA11yInteractiveCount
  ) {
    failures.push(
      `accessible interactive count: expected at least ${expected.minimumA11yInteractiveCount}, got ${Math.max(state.buttonCount, state.a11yInteractiveCount)}`,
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

function scenarioDirectory(root) {
  const absolute = resolve(repoRoot, root)
  mkdirSync(absolute, { recursive: true })
  return absolute
}

function captureScenario(session, url, scenario, outDir) {
  const viewport = manifest.viewports[scenario.viewport]
  if (!viewport) throw new Error(`unknown viewport: ${scenario.viewport}`)
  const fixture = manifest.fixtures[scenario.fixture]
  if (!fixture) throw new Error(`unknown fixture: ${scenario.fixture}`)

  console.log(`[ui] ${scenario.id}: set viewport ${viewport.width}x${viewport.height}`)
  runAgentQuiet(session, ['set', 'viewport', String(viewport.width), String(viewport.height)])
  console.log(`[ui] ${scenario.id}: open ${url}`)
  runAgentQuiet(session, ['open', url])
  console.log(`[ui] ${scenario.id}: load fixture ${scenario.fixture}`)
  loadStorage(session, fixture)

  console.log(`[ui] ${scenario.id}: capture screenshot and state`)
  const screenshot = resolve(outDir, scenario.file)
  runAgentQuiet(session, ['screenshot', screenshot])
  const state = stateProbe(session)
  writeFileSync(resolve(outDir, scenario.id + '.state.json'), JSON.stringify(state, null, 2) + '\n')
  const aria = runAgent(session, ['snapshot', '-i']).stdout
  writeFileSync(resolve(outDir, scenario.id + '.aria.txt'), aria)

  const failures = validateState(scenario, state)
  return { scenario, screenshot, state, failures }
}

function compareScenario(session, scenario, capture, baselineDir, outDir) {
  const baseline = resolve(baselineDir, scenario.file)
  if (!existsSync(baseline)) {
    return {
      id: scenario.id,
      pass: false,
      failures: [`baseline screenshot is missing: ${baseline}`],
    }
  }
  const diffPath = resolve(outDir, scenario.id + '.diff.png')
  const imageDiff = resolve(repoRoot, 'scripts/ui/image_diff.py')
  const result = spawnSync(
    process.env.PYTHON ?? 'python',
    [
      imageDiff,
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
      `pixel mismatch ${mismatchPercent.toFixed(4)}% exceeds ${scenario.maxMismatchPercent}%`,
    )
  }
  const regionFailures = []
  const regionMismatches = {}
  for (const [name, result] of Object.entries(diff.regions ?? {})) {
    const budget = scenario.regionMismatchMaximums?.[name]
    regionMismatches[name] = result.mismatchPercentage
    if (budget !== undefined && result.mismatchPercentage > budget) {
      regionFailures.push(
        `${name} mismatch ${result.mismatchPercentage.toFixed(4)}% exceeds ${budget}%`,
      )
    }
  }
  failures.push(...regionFailures)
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
  ? manifest.scenarios.filter((scenario) => scenario.id === options.scenario)
  : manifest.scenarios
if (scenarios.length === 0) throw new Error(`unknown scenario: ${options.scenario}`)

const outDir = scenarioDirectory(options.out)
const baselineDir = scenarioDirectory(options.baseline)
const results = []
let closed = false
let serverProcess

if (options.serve) {
  const parsedUrl = new URL(options.url)
  const vite = resolve(repoRoot, 'node_modules/vite/bin/vite.js')
  serverProcess = spawn(
    process.execPath,
    [
      vite,
      '--host',
      parsedUrl.hostname,
      '--port',
      parsedUrl.port || '5173',
      '--strictPort',
    ],
    {
      cwd: repoRoot,
      stdio: 'ignore',
      windowsHide: true,
    },
  )
}

try {
  await waitForHttp(options.url)
  for (const scenario of scenarios) {
    const capture = captureScenario(options.session, options.url, scenario, outDir)
    if (options.mode === 'capture') {
      results.push({
        id: scenario.id,
        pass: capture.failures.length === 0,
        failures: capture.failures,
        screenshot: capture.screenshot,
      })
    } else {
      results.push(compareScenario(options.session, scenario, capture, baselineDir, outDir))
    }
  }
} finally {
  runAgentQuiet(options.session, ['close'], { allowFailure: true })
  closed = true
  serverProcess?.kill()
}

const report = {
  schema: 'quadro-ui-parity-report@1',
  mode: options.mode,
  url: options.url,
  generatedAt: new Date().toISOString(),
  scenarios: results,
  pass: results.every((result) => result.pass),
  closed,
}
writeFileSync(resolve(outDir, 'report.json'), JSON.stringify(report, null, 2) + '\n')

for (const result of results) {
  const detail = result.mismatchPercent === undefined
    ? ''
    : ` mismatch=${result.mismatchPercent.toFixed(4)}%`
  console.log(`${result.pass ? 'PASS' : 'FAIL'} ${result.id}${detail}`)
  for (const failure of result.failures) console.log(`  - ${failure}`)
}

process.exitCode = report.pass ? 0 : 1
