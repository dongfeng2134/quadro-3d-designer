import assert from 'node:assert/strict'
import { chromium } from '@playwright/test'
import { PerspectiveCamera, Vector3 } from 'three'

const url = process.argv[2] ?? 'http://127.0.0.1:8000'
const design = {
  tubes: [
    {
      id: 't_a',
      colorId: 4,
      color: 'blue',
      position: [-350, 0, 0],
      direction: [4, 0, 0, 0],
      length: 15,
      visible: true,
    },
    {
      id: 't_b',
      colorId: 2,
      color: 'red',
      position: [300, 200, 350],
      direction: [0, 0, 4, 0],
      length: 15,
      visible: true,
    },
  ],
  connectors: [
    { id: 'c_a1', type: 1, position: [-350, 0, 0], direction: [4, 0, 0, 0], visible: true, bitmask: 4095, id1: 0, id2: 0 },
    { id: 'c_a2', type: 1, position: [-150, 0, 0], direction: [4, 0, 0, 0], visible: true, bitmask: 4095, id1: 0, id2: 0 },
    { id: 'c_b1', type: 1, position: [300, 200, 350], direction: [4, 0, 0, 0], visible: true, bitmask: 4095, id1: 0, id2: 0 },
    { id: 'c_b2', type: 1, position: [300, 200, 550], direction: [4, 0, 0, 0], visible: true, bitmask: 4095, id1: 0, id2: 0 },
  ],
  panels: [],
  slides: [],
  corners: [],
  bridges: [],
}

const groups = [
  [
    [-350, 0, 0],
    [-250, 0, 0],
    [-150, 0, 0],
  ],
  [
    [300, 200, 350],
    [300, 200, 450],
    [300, 200, 550],
  ],
]
const browser = await chromium.launch({ headless: true })
const context = await browser.newContext({
  viewport: { width: 390, height: 844 },
  deviceScaleFactor: 3,
  hasTouch: true,
  isMobile: true,
})
const page = await context.newPage()
const cdp = await context.newCDPSession(page)
const pageErrors = []
page.on('pageerror', error => pageErrors.push(error.message))

async function touchDrag(from, to, steps = 6) {
  await cdp.send('Input.dispatchTouchEvent', {
    type: 'touchStart',
    touchPoints: [{ x: from.x, y: from.y, id: 1 }],
  })
  for (let step = 1; step <= steps; step++) {
    await cdp.send('Input.dispatchTouchEvent', {
      type: 'touchMove',
      touchPoints: [{
        x: from.x + (to.x - from.x) * step / steps,
        y: from.y + (to.y - from.y) * step / steps,
        id: 1,
      }],
    })
  }
  await cdp.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] })
  await page.waitForTimeout(180)
}

async function touchTap(point) {
  await cdp.send('Input.dispatchTouchEvent', {
    type: 'touchStart',
    touchPoints: [{ x: point.x, y: point.y, id: 1 }],
  })
  await page.waitForTimeout(40)
  await cdp.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] })
  await page.waitForTimeout(180)
}

function cameraFor(viewport) {
  const camera = new PerspectiveCamera(50, viewport.width / viewport.height, 0.1, 2000)
  camera.position.set(2, 1.5, 2)
  camera.lookAt(0, 0, 0)
  camera.updateProjectionMatrix()
  camera.updateMatrixWorld()
  return camera
}

function project(viewport, camera, point) {
  const projected = new Vector3(point[0] * 0.001, point[1] * 0.001, point[2] * 0.001).project(camera)
  return {
    x: viewport.left + (projected.x + 1) * viewport.width / 2,
    y: viewport.top + (1 - projected.y) * viewport.height / 2,
  }
}

function boundsFor(viewport, camera, points, margin = 10) {
  const projected = points.map(point => project(viewport, camera, point))
  return {
    left: Math.max(viewport.left, Math.min(...projected.map(point => point.x)) - margin),
    top: Math.max(viewport.top, Math.min(...projected.map(point => point.y)) - margin),
    right: Math.min(viewport.left + viewport.width, Math.max(...projected.map(point => point.x)) + margin),
    bottom: Math.min(viewport.top + viewport.height, Math.max(...projected.map(point => point.y)) + margin),
  }
}

function normalized(from, to) {
  const dx = to.x - from.x
  const dy = to.y - from.y
  const length = Math.hypot(dx, dy)
  return { x: dx / length, y: dy / length }
}

try {
  await page.addInitScript(value => {
    localStorage.setItem('quadro-lang', 'en')
    localStorage.setItem('quadro-autosave', JSON.stringify(value))
  }, { design, selectedColor: 'random', selectedLength: 35 })
  await page.goto(url)
  await page.waitForFunction(() => window.__QUADRO_TEST_STATE__ !== undefined)
  await page.waitForFunction(() => {
    const state = window.__QUADRO_TEST_STATE__
    const box = state?.controls?.['viewport:box-select']
    return box &&
      box.left >= 0 &&
      box.top >= 0 &&
      box.right <= window.innerWidth &&
      box.bottom <= window.innerHeight
  }, null, { polling: 100, timeout: 30000 })
  await page.waitForTimeout(300)

  let state = await page.evaluate(() => window.__QUADRO_TEST_STATE__)
  assert.equal(state.preview, false)
  assert.equal(state.touchSelectionMode, false)
  assert.ok(state.controls['viewport:box-select'], 'touch box-select control missing')

  const viewportBounds = state.controls.viewport
  const viewport = {
    left: viewportBounds.left,
    top: viewportBounds.top,
    width: viewportBounds.right - viewportBounds.left,
    height: viewportBounds.bottom - viewportBounds.top,
  }
  const camera = cameraFor(viewport)

  const box = state.controls['viewport:box-select']
  await touchTap({
    x: (box.left + box.right) / 2,
    y: (box.top + box.bottom) / 2,
  })
  await page.waitForFunction(() => window.__QUADRO_TEST_STATE__.touchSelectionMode === true)

  for (const [index, group] of groups.entries()) {
    const bounds = boundsFor(viewport, camera, group)
    const from = index === 0
      ? { x: bounds.left, y: bounds.top }
      : { x: bounds.right, y: bounds.bottom }
    const to = index === 0
      ? { x: bounds.right, y: bounds.bottom }
      : { x: bounds.left, y: bounds.top }
    await touchDrag(
      from,
      to,
    )
    state = await page.evaluate(() => window.__QUADRO_TEST_STATE__)
    assert.equal(
      state.selectedIds.length,
      (index + 1) * 3,
      `selection after box ${index + 1}: ${JSON.stringify(state.selectedIds)}`,
    )
  }
  assert.equal(state.selectedIds.length, 6)

  const centerQdf = [-25, 100, 275]
  const center = project(viewport, camera, centerQdf)
  const axis = normalized(
    center,
    project(viewport, camera, [centerQdf[0], centerQdf[1] + 450, centerQdf[2]]),
  )
  const before = state.design.tubes.map(tube => tube.position)
  const start = { x: center.x + axis.x * 24, y: center.y + axis.y * 24 }
  const end = { x: center.x + axis.x * 64, y: center.y + axis.y * 64 }
  await touchDrag(start, end)

  state = await page.evaluate(() => window.__QUADRO_TEST_STATE__)
  const deltaY = state.design.tubes[0].position[1] - before[0][1]
  assert.notEqual(deltaY, 0)
  assert.equal(deltaY % 100, 0)
  assert.equal(state.selectedIds.length, 6)

  await page.screenshot({ path: 'tests/ui/actual-rust-touch.png' })
  assert.deepEqual(pageErrors, [], 'page errors')
  console.log('Rust browser touch selection/gizmo: PASS')
} finally {
  await browser.close()
}
