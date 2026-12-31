import assert from 'node:assert/strict'
import { mkdirSync } from 'node:fs'
import { dirname, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { chromium } from '@playwright/test'

const url = process.argv[2] ?? 'http://127.0.0.1:8000'
const repoRoot = resolve(dirname(fileURLToPath(import.meta.url)), '../..')
const browser = await chromium.launch({ headless: true })
const context = await browser.newContext({ viewport: { width: 1440, height: 900 } })
const page = await context.newPage()
const pageErrors = []
page.on('pageerror', error => pageErrors.push(error.message))

async function state(target = page) {
  return target.evaluate(() => window.__QUADRO_TEST_STATE__)
}

async function push(actions, target = page) {
  await target.evaluate(actions => {
    for (const action of actions) {
      window.__QUADRO_PUSH_ACTION__(JSON.stringify(action))
    }
  }, actions)
  await target.mouse.move(1, 1)
  await target.waitForTimeout(180)
}

async function clickControl(key, target = page) {
  const point = await target.evaluate(key => {
    const app = window.__QUADRO_TEST_STATE__
    const rect = app.controls[key]
    if (!rect) return null
    const canvas = document.querySelector('canvas')
    const bounds = canvas.getBoundingClientRect()
    const scaleX = app.pixelsPerPoint * bounds.width / canvas.width
    const scaleY = app.pixelsPerPoint * bounds.height / canvas.height
    return {
      x: bounds.left + (rect.left + rect.right) * 0.5 * scaleX,
      y: bounds.top + (rect.top + rect.bottom) * 0.5 * scaleY,
    }
  }, key)
  assert.ok(point, `missing control rect: ${key}`)
  await target.mouse.move(point.x, point.y)
  await target.mouse.down()
  await target.mouse.up()
  await target.waitForTimeout(160)
}

async function controlKey(key, target = page) {
  await target.keyboard.down('Control')
  await target.waitForTimeout(40)
  await target.keyboard.down(key)
  await target.waitForTimeout(80)
  await target.keyboard.up(key)
  await target.keyboard.up('Control')
  await target.waitForTimeout(180)
}

try {
  await page.goto(url)
  await page.waitForFunction(() => window.__QUADRO_TEST_STATE__?.controls?.viewport)
  await page.evaluate(() => localStorage.removeItem('quadro-autosave'))
  await page.reload()
  await page.waitForFunction(() => window.__QUADRO_TEST_STATE__?.controls?.viewport)
  await page.mouse.click(720, 450)
  await page.waitForTimeout(150)

  let current = await state()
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

  await clickControl('color:green')
  assert.equal((await state()).selectedColor, 'green')
  await clickControl('color:red')
  assert.equal((await state()).selectedColor, 'red')
  await clickControl('viewport:arrow:+X')
  current = await state()
  assert.equal(current.design.tubes.length, 1)
  assert.equal(current.design.connectors.length, 2)
  assert.deepEqual(current.history, { past: 1, future: 0 })
  assert.equal(current.design.tubes[0].color, 'red')
  const horizontal = current.design.tubes[0].id
  const horizontalEnd = current.design.connectors[1].id

  await clickControl('undo')
  current = await state()
  assert.equal(current.design.tubes.length, 0)
  assert.deepEqual(current.history, { past: 0, future: 1 })
  await clickControl('redo')
  current = await state()
  assert.equal(current.design.tubes.length, 1)

  await page.mouse.click(720, 450)
  await page.waitForTimeout(150)
  await controlKey('z')
  assert.equal((await state()).design.tubes.length, 0)
  await controlKey('y')
  assert.equal((await state()).design.tubes.length, 1)

  assert.ok((await state()).controls['viewport:arrow:+X'])
  await clickControl('connector:diagonal')
  current = await state()
  assert.equal(current.diagonal, true)
  assert.ok(current.controls['viewport:arrow:+X+Y'])
  await clickControl('viewport:arrow:+X+Y')
  current = await state()
  assert.equal(current.design.corners.length, 1)
  assert.equal(current.design.corners[0].jointPos[0], 0)
  assert.equal(current.design.corners[0].socketPos[1] > 0, true)
  await clickControl('undo')
  assert.equal((await state()).design.corners.length, 0)

  await push([
    { type: 'ADD_TUBE', connectorId: 'c_origin', direction: [0, 1, 0] },
    { type: 'ADD_TUBE', connectorId: horizontalEnd, direction: [0, 1, 0] },
  ])
  current = await state()
  const vertical = current.design.tubes[1].id
  const verticalEnd = current.design.connectors.find(
    connector => connector.position[0] === 0 && connector.position[1] === 400,
  )?.id
  assert.ok(verticalEnd)
  await push([
    { type: 'ADD_TUBE', connectorId: verticalEnd, direction: [1, 0, 0] },
  ])
  current = await state()
  assert.equal(current.design.tubes.length, 4)
  const topHorizontal = current.design.tubes[3].id

  await push([
    { type: 'ADD_PANEL', tubeId: horizontal },
    { type: 'ADD_PANEL', tubeId: vertical },
  ])
  current = await state()
  assert.equal(current.design.panels.length, 1)
  assert.deepEqual(current.design.panels[0].corners, [
    [0, 0, 0],
    [400, 0, 0],
    [400, 400, 0],
    [0, 400, 0],
  ])
  const panelId = current.design.panels[0].id

  await push([
    { type: 'SET_PANEL_MATERIAL', panelId, material: 'glass' },
    { type: 'FLIP_PANEL', panelId },
    { type: 'EDIT_PANEL_COLOR', panelId, color: '#3182ce' },
  ])
  current = await state()
  assert.equal(current.design.panels[0].material, 'glass')
  assert.equal(current.design.panels[0].normalFlip, true)
  assert.equal(current.design.panels[0].color, '#3182ce')

  await push([
    { type: 'ADD_SLIDE', tubeId: horizontal },
    { type: 'ADD_SLIDE', tubeId: vertical },
  ])
  assert.equal((await state()).design.slides.length, 1)
  await push([
    { type: 'ADD_BRIDGE', tubeId: horizontal },
    { type: 'ADD_BRIDGE', tubeId: topHorizontal },
  ])
  current = await state()
  assert.equal(current.design.bridges.length, 1)

  const beforeProtectedDelete = current.design.tubes.length
  await push([
    { type: 'SELECT', id: horizontal },
    { type: 'DELETE_SELECTED' },
  ])
  current = await state()
  assert.equal(current.design.tubes.length, beforeProtectedDelete)
  assert.equal(current.toast, 'toast.panelBoundary')

  await push([
    { type: 'DELETE_PANEL', panelId },
    { type: 'SELECT', id: horizontal },
    { type: 'DELETE_SELECTED' },
  ])
  current = await state()
  assert.equal(current.design.panels.length, 0)
  assert.equal(current.design.tubes.length, beforeProtectedDelete - 1)

  const saved = await page.evaluate(() => localStorage.getItem('quadro-autosave'))
  assert.ok(saved.includes('"design"'))

  const beforeClear = (await state()).design
  await clickControl('file:clear')
  assert.deepEqual((await state()).design, beforeClear)
  assert.ok((await state()).controls['dialog:clear-confirm'])
  await clickControl('dialog:clear-cancel')
  assert.deepEqual((await state()).design, beforeClear)
  await clickControl('file:clear')
  await clickControl('dialog:clear-confirm')
  current = await state()
  assert.equal(current.design.tubes.length, 0)
  assert.equal(current.design.connectors.length, 1)
  assert.equal(current.design.connectors[0].id, 'c_origin')

  const actualDir = resolve(repoRoot, 'tests/ui/actual-rust')
  mkdirSync(actualDir, { recursive: true })
  await page.screenshot({ path: resolve(actualDir, 'operations.png') })

  const savedBeforePreview = await page.evaluate(
    () => localStorage.getItem('quadro-autosave'),
  )
  const preview = await context.newPage()
  await preview.goto(new URL('/?preview=1', url).toString())
  await preview.waitForFunction(() => window.__QUADRO_TEST_STATE__?.controls?.viewport)
  current = await state(preview)
  assert.equal(current.preview, true)
  assert.equal(current.design.tubes.length, 0)
  await push(
    [{ type: 'ADD_TUBE', connectorId: 'c_origin', direction: [1, 0, 0] }],
    preview,
  )
  current = await state(preview)
  assert.equal(current.design.tubes.length, 0)
  assert.equal(current.toast, 'toast.previewReadOnly')
  assert.equal(
    await preview.evaluate(() => localStorage.getItem('quadro-autosave')),
    savedBeforePreview,
  )
  assert.deepEqual(pageErrors, [])
  console.log('Rust browser reducer integration: PASS')
} finally {
  await browser.close()
}
