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
      position: [-300, 0, -300],
      direction: [4, 0, 0, 0],
      length: 35,
      visible: true,
    },
    {
      id: 't_b',
      colorId: 2,
      color: 'red',
      position: [300, 300, 300],
      direction: [0, 0, 4, 0],
      length: 35,
      visible: true,
    },
  ],
  connectors: [
    { id: 'c_a1', type: 1, position: [-300, 0, -300], direction: [4, 0, 0, 0], visible: true, bitmask: 4095, id1: 0, id2: 0 },
    { id: 'c_a2', type: 1, position: [100, 0, -300], direction: [4, 0, 0, 0], visible: true, bitmask: 4095, id1: 0, id2: 0 },
    { id: 'c_b1', type: 1, position: [300, 300, 300], direction: [4, 0, 0, 0], visible: true, bitmask: 4095, id1: 0, id2: 0 },
    { id: 'c_b2', type: 1, position: [300, 300, 700], direction: [4, 0, 0, 0], visible: true, bitmask: 4095, id1: 0, id2: 0 },
  ],
  panels: [],
  slides: [],
  corners: [],
  bridges: [],
}

const browser = await chromium.launch({ headless: true })
const context = await browser.newContext({ viewport: { width: 1440, height: 900 } })
const page = await context.newPage()
const pageErrors = []
page.on('pageerror', error => pageErrors.push(error.message))

async function state() {
  return page.evaluate(() => window.__QUADRO_TEST_STATE__)
}

async function mouseDrag(from, to, { button = 'left', steps = 6 } = {}) {
  await page.mouse.move(from.x, from.y)
  await page.mouse.down({ button })
  for (let step = 1; step <= steps; step++) {
    await page.mouse.move(
      from.x + (to.x - from.x) * step / steps,
      from.y + (to.y - from.y) * step / steps,
    )
  }
  await page.mouse.up({ button })
  await page.waitForTimeout(180)
}

async function clickControl(key) {
  const rect = await page.evaluate(key => {
    const app = window.__QUADRO_TEST_STATE__
    const rect = app.controls[key]
    if (!rect) return null
    const canvas = document.querySelector('canvas')
    const bounds = canvas.getBoundingClientRect()
    const scaleX = app.pixelsPerPoint * bounds.width / canvas.width
    const scaleY = app.pixelsPerPoint * bounds.height / canvas.height
    return {
      left: bounds.left + rect.left * scaleX,
      top: bounds.top + rect.top * scaleY,
      right: bounds.left + rect.right * scaleX,
      bottom: bounds.top + rect.bottom * scaleY,
    }
  }, key)
  assert.ok(rect, `missing control rect: ${key}`)
  const x = (rect.left + rect.right) / 2
  const y = (rect.top + rect.bottom) / 2
  await page.mouse.move(x, y)
  await page.mouse.down()
  await page.mouse.up()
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

function normalized(from, to) {
  const dx = to.x - from.x
  const dy = to.y - from.y
  const length = Math.hypot(dx, dy)
  return { x: dx / length, y: dy / length }
}

function positions(current) {
  return current.design.tubes.map(tube => ({ id: tube.id, position: tube.position }))
}

try {
  await page.addInitScript(value => {
    localStorage.setItem('quadro-lang', 'en')
    localStorage.setItem('quadro-autosave', JSON.stringify(value))
  }, { design, selectedColor: 'random', selectedLength: 35 })
  await page.goto(url)
  await page.waitForFunction(() => window.__QUADRO_TEST_STATE__ !== undefined)
  await page.waitForTimeout(250)

  let current = await state()
  const viewportBounds = current.controls.viewport
  assert.ok(viewportBounds, 'missing viewport bounds')
  const viewport = {
    left: viewportBounds.left,
    top: viewportBounds.top,
    width: viewportBounds.right - viewportBounds.left,
    height: viewportBounds.bottom - viewportBounds.top,
  }
  const camera = cameraFor(viewport)
  const before = positions(current)

  await mouseDrag(
    { x: viewport.left + 8, y: viewport.top + 8 },
    { x: viewport.left + viewport.width - 8, y: viewport.top + viewport.height - 8 },
  )
  current = await state()
  assert.equal(current.selectedIds.length, 6)

  const centerQdf = [0, 150, 200]
  const center = project(viewport, camera, centerQdf)
  const axis = normalized(
    center,
    project(viewport, camera, [centerQdf[0], centerQdf[1] + 450, centerQdf[2]]),
  )
  const start = { x: center.x + axis.x * 24, y: center.y + axis.y * 24 }
  const end = { x: center.x + axis.x * 64, y: center.y + axis.y * 64 }

  await page.mouse.move(start.x, start.y)
  await page.mouse.down()
  await page.mouse.up()
  await page.waitForTimeout(160)
  assert.deepEqual((await state()).history, { past: 0, future: 0 })

  await mouseDrag(start, end)
  current = await state()
  const moved = positions(current)
  const deltaY = moved[0].position[1] - before[0].position[1]
  assert.notEqual(deltaY, 0)
  assert.equal(deltaY % 100, 0)
  assert.deepEqual(current.history, { past: 1, future: 0 })

  await clickControl('undo')
  assert.deepEqual(positions(await state()), before)
  assert.deepEqual((await state()).history, { past: 0, future: 1 })
  await clickControl('redo')
  assert.deepEqual(positions(await state()), moved)
  assert.deepEqual((await state()).history, { past: 1, future: 0 })

  const movedCenterQdf = [centerQdf[0], centerQdf[1] + deltaY, centerQdf[2]]
  const movedCenter = project(viewport, camera, movedCenterQdf)
  const movedAxis = normalized(
    movedCenter,
    project(viewport, camera, [movedCenterQdf[0], movedCenterQdf[1] + 450, movedCenterQdf[2]]),
  )
  await page.locator('canvas').focus()
  await page.keyboard.down('Alt')
  await mouseDrag(
    { x: movedCenter.x + movedAxis.x * 24, y: movedCenter.y + movedAxis.y * 24 },
    { x: movedCenter.x + movedAxis.x * 42, y: movedCenter.y + movedAxis.y * 42 },
  )
  await page.keyboard.up('Alt')
  const freeMoved = positions(await state())
  const freeDeltaY = freeMoved[0].position[1] - moved[0].position[1]
  assert.notEqual(freeDeltaY, 0)
  assert.notEqual(freeDeltaY % 100, 0)

  const screenshotBefore = await page.screenshot()
  const rotateStart = {
    x: viewport.left + viewport.width * 0.72,
    y: viewport.top + viewport.height * 0.2,
  }
  await mouseDrag(rotateStart, { x: rotateStart.x + 80, y: rotateStart.y + 50 }, { button: 'right' })
  const screenshotAfter = await page.screenshot()
  assert.notDeepEqual(screenshotAfter, screenshotBefore)
  assert.deepEqual(positions(await state()), freeMoved)
  assert.equal((await state()).selectedIds.length, 6)

  const beforeZoom = await page.screenshot()
  await clickControl('viewport:zoom-in')
  const afterZoom = await page.screenshot()
  assert.notDeepEqual(afterZoom, beforeZoom, 'zoom-in had no visible effect')
  assert.deepEqual(positions(await state()), freeMoved)

  const selectionPage = await context.newPage()
  await selectionPage.goto(url)
  await selectionPage.evaluate(value => {
    localStorage.setItem('quadro-lang', 'en')
    localStorage.setItem('quadro-autosave', JSON.stringify(value))
  }, { design, selectedColor: 'random', selectedLength: 35 })
  await selectionPage.reload()
  await selectionPage.waitForFunction(() => window.__QUADRO_TEST_STATE__ !== undefined)
  await selectionPage.waitForTimeout(250)

  let selectionState = await selectionPage.evaluate(() => window.__QUADRO_TEST_STATE__)
  const selectionViewportBounds = selectionState.controls.viewport
  const selectionViewport = {
    left: selectionViewportBounds.left,
    top: selectionViewportBounds.top,
    width: selectionViewportBounds.right - selectionViewportBounds.left,
    height: selectionViewportBounds.bottom - selectionViewportBounds.top,
  }
  const selectionCamera = cameraFor(selectionViewport)
  const tubeA = project(selectionViewport, selectionCamera, [-100, 0, -300])
  const tubeB = project(selectionViewport, selectionCamera, [300, 300, 500])
  const beforeHover = await selectionPage.screenshot()
  await selectionPage.mouse.move(tubeA.x, tubeA.y)
  await selectionPage.waitForFunction(() => window.__QUADRO_TEST_STATE__.hoveredId === 't_a')
  const afterHover = await selectionPage.screenshot()
  assert.notDeepEqual(afterHover, beforeHover)
  await selectionPage.mouse.click(tubeA.x, tubeA.y)
  await selectionPage.waitForTimeout(160)
  assert.deepEqual(
    (await selectionPage.evaluate(() => window.__QUADRO_TEST_STATE__)).selectedIds,
    ['t_a'],
  )
  await selectionPage.keyboard.down('Shift')
  await selectionPage.mouse.click(tubeB.x, tubeB.y)
  await selectionPage.keyboard.up('Shift')
  await selectionPage.waitForTimeout(160)
  selectionState = await selectionPage.evaluate(() => window.__QUADRO_TEST_STATE__)
  assert.deepEqual(selectionState.selectedIds, ['t_a', 't_b'])

  const panelDesign = {
    tubes: [],
    connectors: [{ id: 'c_origin', type: 1, position: [0, 0, 0], direction: [4, 0, 0, 0], visible: true, bitmask: 4095, id1: 0, id2: 0 }],
    panels: [{
      id: 'p_pick',
      corners: [[0, 0, 0], [400, 0, 0], [400, 400, 0], [0, 400, 0]],
      color: '#38a169',
      material: 'solid',
    }],
    slides: [],
    corners: [],
    bridges: [],
  }
  await selectionPage.evaluate(value => {
    localStorage.setItem('quadro-autosave', JSON.stringify(value))
  }, { design: panelDesign, selectedColor: 'random', selectedLength: 35 })
  await selectionPage.reload()
  await selectionPage.waitForFunction(() => window.__QUADRO_TEST_STATE__ !== undefined)
  await selectionPage.waitForTimeout(250)
  const panelPoint = project(selectionViewport, selectionCamera, [200, 200, 0])
  await selectionPage.mouse.click(panelPoint.x, panelPoint.y)
  await selectionPage.waitForTimeout(160)
  selectionState = await selectionPage.evaluate(() => window.__QUADRO_TEST_STATE__)
  assert.equal(selectionState.selectedId, 'p_pick')
  const materialPoint = await selectionPage.evaluate(() => {
    const app = window.__QUADRO_TEST_STATE__
    const rect = app.controls['panel:material:glass']
    const canvas = document.querySelector('canvas')
    const bounds = canvas.getBoundingClientRect()
    const scaleX = app.pixelsPerPoint * bounds.width / canvas.width
    const scaleY = app.pixelsPerPoint * bounds.height / canvas.height
    return {
      x: bounds.left + (rect.left + rect.right) * 0.5 * scaleX,
      y: bounds.top + (rect.top + rect.bottom) * 0.5 * scaleY,
    }
  })
  await selectionPage.mouse.click(materialPoint.x, materialPoint.y)
  await selectionPage.waitForFunction(
    () => window.__QUADRO_TEST_STATE__.design.panels[0].material === 'glass',
  )
  const panelRow = await selectionPage.evaluate(() => {
    const app = window.__QUADRO_TEST_STATE__
    const key = Object.keys(app.controls)
      .find(key => key.startsWith('parts:panel:') && !key.startsWith('parts:panel-color:'))
    const rect = app.controls[key]
    const canvas = document.querySelector('canvas')
    const bounds = canvas.getBoundingClientRect()
    const scaleX = app.pixelsPerPoint * bounds.width / canvas.width
    const scaleY = app.pixelsPerPoint * bounds.height / canvas.height
    return {
      x: bounds.left + (rect.left + rect.right) * 0.5 * scaleX,
      y: bounds.top + (rect.top + rect.bottom) * 0.5 * scaleY,
    }
  })
  await selectionPage.mouse.click(panelRow.x, panelRow.y)
  await selectionPage.waitForFunction(
    () => window.__QUADRO_TEST_STATE__.highlightedIds.includes('p_pick'),
  )

  const fidelityDesign = {
    ...design,
    tubes: design.tubes.map((tube, index) => (
      index === 0 ? { ...tube, customTube: 'keep' } : tube
    )),
  }
  await selectionPage.evaluate(value => {
    localStorage.setItem('quadro-lang', 'en')
    localStorage.setItem('quadro-autosave', JSON.stringify(value))
  }, { design: fidelityDesign, selectedColor: 'random', selectedLength: 35 })
  await selectionPage.reload()
  await selectionPage.waitForFunction(() => window.__QUADRO_TEST_STATE__ !== undefined)
  await selectionPage.waitForTimeout(250)
  const greenPoint = await selectionPage.evaluate(() => {
    const app = window.__QUADRO_TEST_STATE__
    const rect = app.controls['color:green']
    const canvas = document.querySelector('canvas')
    const bounds = canvas.getBoundingClientRect()
    const scaleX = app.pixelsPerPoint * bounds.width / canvas.width
    const scaleY = app.pixelsPerPoint * bounds.height / canvas.height
    return {
      x: bounds.left + (rect.left + rect.right) * 0.5 * scaleX,
      y: bounds.top + (rect.top + rect.bottom) * 0.5 * scaleY,
    }
  })
  await selectionPage.mouse.click(greenPoint.x, greenPoint.y)
  await selectionPage.waitForTimeout(180)
  const persisted = await selectionPage.evaluate(() => JSON.parse(localStorage.getItem('quadro-autosave')))
  assert.equal(persisted.selectedColor, 'green')
  assert.equal(persisted.design.tubes[0].customTube, 'keep')

  const fileContext = await browser.newContext({ viewport: { width: 1440, height: 900 } })
  const filePage = await fileContext.newPage()
  await filePage.addInitScript(() => {
    window.__WRITTEN__ = ''
    window.__WRITE_COUNT__ = 0
    const handle = {
      name: 'design.json',
      async createWritable() {
        return {
          async write(text) {
            window.__WRITTEN__ = text
            window.__WRITE_COUNT__ += 1
          },
          async close() {},
        }
      },
      async getFile() {
        return new File([window.__WRITTEN__], 'design.json', { type: 'application/json' })
      },
    }
    Object.defineProperty(window, 'showSaveFilePicker', {
      configurable: true,
      value: async () => handle,
    })
    Object.defineProperty(window, 'showOpenFilePicker', {
      configurable: true,
      value: async () => [handle],
    })
  })
  await filePage.goto(url)
  await filePage.waitForFunction(() => window.__QUADRO_TEST_STATE__ !== undefined)
  await filePage.waitForTimeout(250)
  const newFilePoint = await filePage.evaluate(() => {
    const app = window.__QUADRO_TEST_STATE__
    const rect = app.controls['file:new']
    const canvas = document.querySelector('canvas')
    const bounds = canvas.getBoundingClientRect()
    const scaleX = app.pixelsPerPoint * bounds.width / canvas.width
    const scaleY = app.pixelsPerPoint * bounds.height / canvas.height
    return {
      x: bounds.left + (rect.left + rect.right) * 0.5 * scaleX,
      y: bounds.top + (rect.top + rect.bottom) * 0.5 * scaleY,
    }
  })
  await filePage.mouse.click(newFilePoint.x, newFilePoint.y)
  await filePage.waitForFunction(() => window.__WRITE_COUNT__ === 1)

  const writeDesignOne = { ...design, tubes: design.tubes.map(tube => ({ ...tube })) }
  const writeDesignTwo = {
    ...writeDesignOne,
    tubes: [
      ...writeDesignOne.tubes,
      {
        id: 't_write',
        colorId: 2,
        color: 'red',
        position: [0, 0, 0],
        direction: [4, 0, 0, 0],
        length: 35,
        visible: true,
      },
    ],
  }
  await filePage.evaluate(([first, second]) => {
    window.__QUADRO_PUSH_ACTION__(JSON.stringify({ type: 'COMMIT_DESIGN', design: first }))
    window.__QUADRO_PUSH_ACTION__(JSON.stringify({ type: 'COMMIT_DESIGN', design: second }))
    const canvas = document.querySelector('canvas')
    canvas.dispatchEvent(new PointerEvent('pointermove', {
      bubbles: true,
      pointerId: 1,
      pointerType: 'mouse',
      clientX: 1,
      clientY: 1,
    }))
  }, [writeDesignOne, writeDesignTwo])
  await filePage.waitForTimeout(250)
  assert.equal(await filePage.evaluate(() => window.__WRITE_COUNT__), 1)
  await filePage.waitForTimeout(600)
  assert.equal(await filePage.evaluate(() => window.__WRITE_COUNT__), 2)
  const lastWritten = await filePage.evaluate(() => JSON.parse(window.__WRITTEN__))
  assert.equal(lastWritten.tubes[2].id, 't_write')
  await fileContext.close()

  assert.deepEqual(pageErrors, [], 'page errors')
  console.log('Rust browser marquee/gizmo/snap/camera: PASS')
} finally {
  await browser.close()
}
