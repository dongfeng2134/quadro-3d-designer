import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { closeSync, existsSync, openSync, readFileSync, unlinkSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const url = process.argv[2] ?? 'http://127.0.0.1:8000'
const session = 'quadro-rust-operations'
const repoRoot = resolve(dirname(fileURLToPath(import.meta.url)), '../..')
let commandIndex = 0

function agentBinary() {
  if (process.platform !== 'win32') return process.env.AGENT_BROWSER_BIN ?? 'agent-browser'
  const packageRoot = join(process.env.APPDATA ?? '', 'npm', 'node_modules', 'agent-browser', 'bin')
  for (const name of ['agent-browser-win32-x64.exe', 'agent-browser-win32-arm64.exe']) {
    const candidate = join(packageRoot, name)
    if (existsSync(candidate)) return candidate
  }
  throw new Error('agent-browser native executable not found')
}

function browser(...args) {
  if (process.env.QUADRO_UI_DEBUG === '1') {
    console.error(`[ui] ${args.join(' ')}`)
  }
  const outputPath = join(tmpdir(), `quadro-ui-${process.pid}-${commandIndex++}.log`)
  const outputFd = openSync(outputPath, 'w')
  const result = spawnSync(agentBinary(), ['--session', session, ...args], {
    cwd: repoRoot,
    stdio: ['ignore', outputFd, outputFd],
  })
  closeSync(outputFd)
  const output = readFileSync(outputPath, 'utf8')
  unlinkSync(outputPath)
  if (result.error) throw result.error
  if (result.status !== 0) {
    throw new Error(
      `agent-browser ${args.join(' ')} failed (${result.status})\n${output}`,
    )
  }
  return output.trim()
}

function push(actions) {
  const encoded = JSON.stringify(actions)
  browser(
    'eval',
    `(()=>{for(const action of ${encoded}){window.__QUADRO_PUSH_ACTION__(JSON.stringify(action))}return true})()`,
  )
  browser('click', 'canvas')
  browser('wait', '180')
}

function clickRect(key, rect) {
  assert.ok(rect, `missing control rect: ${key}`)
  const x = (rect.left + rect.right) / 2
  const y = (rect.top + rect.bottom) / 2
  browser('mouse', 'move', String(Math.round(x)), String(Math.round(y)))
  browser('mouse', 'down', 'left')
  browser('mouse', 'up', 'left')
  browser('wait', '160')
}

function clickControl(key) {
  clickRect(key, state().controls[key])
}

function state() {
  const text = browser(
    'eval',
    `JSON.stringify(window.__QUADRO_TEST_STATE__)`,
  )
  return JSON.parse(JSON.parse(text))
}

browser('open', url)
browser('set', 'viewport', '1440', '900')
browser('reload')
browser('eval', `localStorage.removeItem('quadro-autosave');location.reload();'ok'`)
browser('wait', '600')
browser('click', 'canvas')
browser('wait', '150')

let current = state()
assert.equal(current.selectedId, 'c_origin')
for (const control of [
  'color:red',
  'length:35',
  'viewport:arrow:+X',
  'viewport:zoom-in',
  'viewport:zoom-out',
  'undo',
  'redo',
]) {
  assert.ok(current.controls[control], `missing control rect: ${control}`)
}

browser(
  'eval',
  `(()=>{const button=[...document.querySelectorAll('#quadro-a11y button')].find(item=>['green','绿'].includes(item.textContent));if(!button)throw new Error('accessible green button missing');button.click();return true})()`,
)
browser('wait', '160')
assert.equal(state().selectedColor, 'green')

clickControl('color:red')
assert.equal(state().selectedColor, 'red')
clickControl('viewport:arrow:+X')
current = state()
assert.equal(current.design.tubes.length, 1)
assert.equal(current.design.connectors.length, 2)
assert.deepEqual(current.history, { past: 1, future: 0 })
assert.equal(current.design.tubes[0].color, 'red')
const horizontal = current.design.tubes[0].id
const horizontalEnd = current.design.connectors[1].id

clickControl('undo')
current = state()
assert.equal(current.design.tubes.length, 0)
assert.deepEqual(current.history, { past: 0, future: 1 })
clickControl('redo')
current = state()
assert.equal(current.design.tubes.length, 1)

// Keyboard shortcuts use the same reducer path as the toolbar buttons.
browser('click', 'canvas')
browser('press', 'Control+z')
browser('wait', '180')
assert.equal(state().design.tubes.length, 0)
browser('press', 'Control+y')
browser('wait', '180')
assert.equal(state().design.tubes.length, 1)

// The 45-degree flow uses 3D diagonal arrows and removes the axis directions.
assert.ok(state().controls['viewport:arrow:+X'])
browser(
  'eval',
  `(()=>{const button=[...document.querySelectorAll('#quadro-a11y button')].find(item=>item.textContent.includes('45°'));if(!button)throw new Error('accessible 45-degree button missing');button.click();return true})()`,
)
browser('wait', '180')
current = state()
assert.equal(current.diagonal, true)
assert.ok(current.controls['viewport:arrow:+X+Y'])
clickControl('viewport:arrow:+X+Y')
current = state()
assert.equal(current.design.corners.length, 1)
assert.equal(current.design.corners[0].jointPos[0], 0)
assert.equal(current.design.corners[0].socketPos[1] > 0, true)
clickControl('undo')
assert.equal(state().design.corners.length, 0)

push([
  { type: 'ADD_TUBE', connectorId: 'c_origin', direction: [0, 1, 0] },
  { type: 'ADD_TUBE', connectorId: horizontalEnd, direction: [0, 1, 0] },
])
current = state()
const vertical = current.design.tubes[1].id
const verticalEnd = current.design.connectors.find(
  connector => connector.position[0] === 0 && connector.position[1] === 400,
)?.id
assert.ok(verticalEnd)
push([
  { type: 'ADD_TUBE', connectorId: verticalEnd, direction: [1, 0, 0] },
])
current = state()
assert.equal(current.design.tubes.length, 4)
const topHorizontal = current.design.tubes[3].id

push([
  { type: 'ADD_PANEL', tubeId: horizontal },
  { type: 'ADD_PANEL', tubeId: vertical },
])
current = state()
assert.equal(current.design.panels.length, 1)
assert.deepEqual(current.design.panels[0].corners, [
  [0, 0, 0],
  [400, 0, 0],
  [400, 400, 0],
  [0, 400, 0],
])
const panelId = current.design.panels[0].id

push([
  { type: 'SET_PANEL_MATERIAL', panelId, material: 'glass' },
  { type: 'FLIP_PANEL', panelId },
  { type: 'EDIT_PANEL_COLOR', panelId, color: '#3182ce' },
])
current = state()
assert.equal(current.design.panels[0].material, 'glass')
assert.equal(current.design.panels[0].normalFlip, true)
assert.equal(current.design.panels[0].color, '#3182ce')

push([
  { type: 'ADD_SLIDE', tubeId: horizontal },
  { type: 'ADD_SLIDE', tubeId: vertical },
])
current = state()
assert.equal(current.design.slides.length, 1)
push([
  { type: 'ADD_BRIDGE', tubeId: horizontal },
  { type: 'ADD_BRIDGE', tubeId: topHorizontal },
])
current = state()
assert.equal(current.design.bridges.length, 1)

const beforeProtectedDelete = current.design.tubes.length
push([
  { type: 'SELECT', id: horizontal },
  { type: 'DELETE_SELECTED' },
])
current = state()
assert.equal(current.design.tubes.length, beforeProtectedDelete)
assert.equal(current.toast, 'toast.panelBoundary')

push([
  { type: 'DELETE_PANEL', panelId },
  { type: 'SELECT', id: horizontal },
  { type: 'DELETE_SELECTED' },
])
current = state()
assert.equal(current.design.panels.length, 0)
assert.equal(current.design.tubes.length, beforeProtectedDelete - 1)

const saved = browser(
  'eval',
  `localStorage.getItem('quadro-autosave')`,
)
assert.ok(JSON.parse(saved).includes('"design"'))

const beforeClear = state().design
clickControl('file:clear')
assert.deepEqual(state().design, beforeClear)
assert.ok(state().controls['dialog:clear-confirm'], 'missing clear confirmation')
clickControl('dialog:clear-cancel')
assert.deepEqual(state().design, beforeClear)
clickControl('file:clear')
clickControl('dialog:clear-confirm')
current = state()
assert.equal(current.design.tubes.length, 0)
assert.equal(current.design.connectors.length, 1)
assert.equal(current.design.connectors[0].id, 'c_origin')

browser('screenshot', 'tests/ui/actual-rust-operations.png')

const savedBeforePreview = browser('eval', `localStorage.getItem('quadro-autosave')`)
const previewUrl = new URL('/?preview=1', url).toString()
browser('open', previewUrl)
browser('wait', '500')
current = state()
assert.equal(current.preview, true)
assert.equal(current.design.tubes.length, 0)
push([{ type: 'ADD_TUBE', connectorId: 'c_origin', direction: [1, 0, 0] }])
current = state()
assert.equal(current.design.tubes.length, 0)
assert.equal(current.toast, 'toast.previewReadOnly')
assert.equal(browser('eval', `localStorage.getItem('quadro-autosave')`), savedBeforePreview)

browser('close')

console.log('Rust browser operations: PASS')
