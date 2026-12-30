import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { mkdirSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { chromium } from '@playwright/test'
import { PerspectiveCamera, Vector3 } from 'three'

const url = process.argv[2] ?? 'http://127.0.0.1:8000'
const repoRoot = resolve(dirname(fileURLToPath(import.meta.url)), '../..')
const DESKTOP = { width: 1440, height: 900 }
const MOBILE = { width: 390, height: 844 }
const COLOR_HEX = {
  red: '#e53e3e',
  green: '#38a169',
  blue: '#3182ce',
  yellow: '#ecc94b',
}
const browser = await chromium.launch({ headless: true })
const errorsByPage = new WeakMap()

const origin = {
  id: 'c_origin',
  type: 1,
  position: [0, 0, 0],
  direction: [4, 0, 0, 0],
  visible: true,
  bitmask: 4095,
  id1: 0,
  id2: 0,
}

function connector(id, position, direction = [4, 0, 0, 0]) {
  return { ...origin, id, position, direction }
}

function tube(id, color, position, direction, extra = {}) {
  return {
    id,
    colorId: color === 'red' ? 2 : color === 'green' ? 3 : 4,
    color,
    position,
    direction,
    length: 35,
    visible: true,
    ...extra,
  }
}

function design(tubes = [], connectors = [], extra = {}) {
  return {
    tubes,
    connectors,
    panels: [],
    slides: [],
    corners: [],
    bridges: [],
    ...extra,
  }
}

function saved(designValue, selectedColor = 'random', selectedLength = 35) {
  return { design: designValue, selectedColor, selectedLength }
}

function installSavePickerStub() {
  window.__SAVE_CALLS__ = 0
  window.__WRITE_COUNT__ = 0
  window.__WRITTEN__ = ''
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
    value: async () => {
      window.__SAVE_CALLS__ += 1
      return handle
    },
  })
}

function installOpenPickerStub(text) {
  window.__OPEN_CALLS__ = 0
  const handle = {
    name: 'opened.json',
    async getFile() {
      return new File([text], 'opened.json', { type: 'application/json' })
    },
  }
  Object.defineProperty(window, 'showOpenFilePicker', {
    configurable: true,
    value: async () => {
      window.__OPEN_CALLS__ += 1
      return [handle]
    },
  })
}

async function openPage({
  viewport = DESKTOP,
  deviceScaleFactor = 1,
  savedState = null,
  language = 'en',
  initScript = null,
  initArg = null,
} = {}) {
  const context = await browser.newContext({
    viewport,
    deviceScaleFactor,
    acceptDownloads: true,
  })
  const page = await context.newPage()
  const errors = []
  page.on('pageerror', error => errors.push(error.message))
  page.on('console', message => {
    if (message.type() === 'error') errors.push(`console: ${message.text()}`)
  })
  await page.addInitScript(
    ({ savedState, language }) => {
      localStorage.setItem('quadro-lang', language)
      if (savedState) {
        localStorage.setItem('quadro-autosave', JSON.stringify(savedState))
      } else {
        localStorage.removeItem('quadro-autosave')
      }
    },
    { savedState, language },
  )
  if (initScript) {
    await page.addInitScript(initScript, initArg)
  }
  await page.goto(url)
  await page.waitForFunction(() => window.__QUADRO_TEST_STATE__ !== undefined, {
    timeout: 30000,
  })
  await page.waitForFunction(() => {
    const app = window.__QUADRO_TEST_STATE__
    const viewport = app?.controls?.viewport
    if (!viewport) return false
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
  }, null, { polling: 150, timeout: 30000 })
  await page.waitForTimeout(300)
  errorsByPage.set(page, errors)
  return { context, page, errors }
}

function assertPageClean(page, label) {
  const errors = errorsByPage.get(page) ?? []
  assert.deepEqual(errors, [], `page errors after ${label}`)
}

function assertCropMismatch(baseline, actual, maximum, diffName) {
  const diff = join(dirname(actual), diffName)
  const result = spawnSync(
    'python',
    [
      resolve(repoRoot, 'scripts/ui/image_diff.py'),
      resolve(repoRoot, 'tests/ui/baseline', baseline),
      actual,
      diff,
    ],
    { cwd: repoRoot, encoding: 'utf8' },
  )
  assert.equal(result.status, 0, result.stderr || result.stdout)
  const report = JSON.parse(result.stdout)
  assert.ok(
    report.mismatchPercentage <= maximum,
    `${baseline} mismatch ${report.mismatchPercentage}% exceeds ${maximum}%`,
  )
}

async function closePage(info) {
  assertPageClean(info.page, 'closing page')
  await info.context.close()
}

async function state(page) {
  return page.evaluate(() => window.__QUADRO_TEST_STATE__)
}

async function canvasMapping(page) {
  return page.evaluate(() => {
    const canvas = document.querySelector('canvas')
    const css = canvas.getBoundingClientRect()
    const app = window.__QUADRO_TEST_STATE__
    return {
      left: css.left,
      top: css.top,
      scaleX: app.pixelsPerPoint * css.width / canvas.width,
      scaleY: app.pixelsPerPoint * css.height / canvas.height,
      canvasWidth: canvas.width,
      canvasHeight: canvas.height,
      cssWidth: css.width,
      cssHeight: css.height,
      dpr: window.devicePixelRatio,
    }
  })
}

async function visualRect(page, key) {
  const current = await state(page)
  const rect = current.controls[key]
  if (!rect) return null
  const mapping = await canvasMapping(page)
  return {
    left: mapping.left + rect.left * mapping.scaleX,
    top: mapping.top + rect.top * mapping.scaleY,
    right: mapping.left + rect.right * mapping.scaleX,
    bottom: mapping.top + rect.bottom * mapping.scaleY,
  }
}

async function ensureVisible(page, key, scrollRegion = 'auto') {
  for (let attempt = 0; attempt < 14; attempt++) {
    const rect = await visualRect(page, key)
    assert.ok(rect, `missing visible control: ${key}`)
    const bounds = await page.evaluate(() => ({
      width: window.innerWidth,
      height: window.innerHeight,
    }))
    if (
      rect.left >= 0 &&
      rect.right <= bounds.width &&
      rect.top >= 0 &&
      rect.bottom <= bounds.height
    ) {
      return rect
    }
    const region = scrollRegion === 'auto'
      ? rect.right <= 240
        ? 'toolbar'
        : rect.left >= bounds.width - 240
          ? 'parts'
          : 'toolbar'
      : scrollRegion
    const point = region === 'parts'
      ? { x: bounds.width - 100, y: bounds.height * 0.45 }
      : bounds.width < 768
        ? { x: bounds.width * 0.5, y: 610 }
        : { x: 112, y: bounds.height * 0.55 }
    await page.mouse.move(point.x, point.y)
    await page.mouse.wheel(0, rect.top < 0 ? -420 : 420)
    await page.waitForTimeout(140)
  }
  throw new Error(`control did not become visible: ${key}`)
}

async function clickControl(page, key, { scrollRegion = 'auto' } = {}) {
  const rect = await ensureVisible(page, key, scrollRegion)
  await page.mouse.click((rect.left + rect.right) / 2, (rect.top + rect.bottom) / 2)
  await page.waitForTimeout(180)
  assertPageClean(page, key)
}

async function logicalToCss(page, point) {
  const mapping = await canvasMapping(page)
  return {
    x: mapping.left + point.x * mapping.scaleX,
    y: mapping.top + point.y * mapping.scaleY,
  }
}

function cameraFor(viewport) {
  const camera = new PerspectiveCamera(
    50,
    viewport.width / viewport.height,
    0.1,
    2000,
  )
  camera.position.set(2, 1.5, 2)
  camera.lookAt(0, 0, 0)
  camera.updateProjectionMatrix()
  camera.updateMatrixWorld()
  return camera
}

function project(viewport, camera, point) {
  const projected = new Vector3(
    point[0] * 0.001,
    point[1] * 0.001,
    point[2] * 0.001,
  ).project(camera)
  return {
    x: viewport.left + (projected.x + 1) * viewport.width / 2,
    y: viewport.top + (1 - projected.y) * viewport.height / 2,
  }
}

async function pickObject(page, point, expectedId, { expectSelected = true } = {}) {
  const current = await state(page)
  const bounds = current.controls.viewport
  const viewport = {
    left: bounds.left,
    top: bounds.top,
    width: bounds.right - bounds.left,
    height: bounds.bottom - bounds.top,
  }
  const projected = project(viewport, cameraFor(viewport), point)
  const css = await logicalToCss(page, projected)
  await page.mouse.move(css.x, css.y)
  await page.waitForFunction(
    id => window.__QUADRO_TEST_STATE__.hoveredId === id,
    expectedId,
    { timeout: 4000 },
  )
  await page.mouse.click(css.x, css.y)
  if (expectSelected) {
    await page.waitForFunction(
      id => window.__QUADRO_TEST_STATE__.selectedId === id,
      expectedId,
      { timeout: 4000 },
    )
  }
  await page.waitForTimeout(180)
  assertPageClean(page, `pick ${expectedId}`)
}

async function clickCanvasRect(page, key) {
  const rect = await visualRect(page, key)
  assert.ok(rect, `missing canvas control: ${key}`)
  await page.mouse.click((rect.left + rect.right) / 2, (rect.top + rect.bottom) / 2)
  await page.waitForTimeout(180)
  assertPageClean(page, key)
}

async function testRootControls() {
  const info = await openPage()
  const { page, context } = info
  try {
    const mapping = await canvasMapping(page)
    assert.equal(
      mapping.canvasWidth,
      Math.round(mapping.cssWidth * mapping.dpr),
      'canvas backing width must follow CSS size and DPR',
    )
    assert.equal(
      mapping.canvasHeight,
      Math.round(mapping.cssHeight * mapping.dpr),
      'canvas backing height must follow CSS size and DPR',
    )

    await pickObject(page, [0, 0, 0], 'c_origin')
    for (const color of ['red', 'green', 'blue', 'yellow', 'random']) {
      await clickControl(page, `color:${color}`)
      assert.equal((await state(page)).selectedColor, color)
    }
    for (const length of [15, 25, 35]) {
      await clickControl(page, `length:${length}`)
      assert.equal((await state(page)).selectedLength, length)
    }

    await clickControl(page, 'layout:language')
    assert.equal((await state(page)).language, 'zh')
    await clickControl(page, 'layout:language')
    assert.equal((await state(page)).language, 'en')

    const openedUrls = []
    await context.route('https://github.com/**', async route => {
      openedUrls.push(route.request().url())
      await route.fulfill({ status: 200, contentType: 'text/html', body: 'ok' })
    })
    const popupPromise = context.waitForEvent('page')
    await clickControl(page, 'layout:github')
    const popup = await popupPromise
    await popup.waitForLoadState('domcontentloaded')
    assert.deepEqual(openedUrls, [
      'https://github.com/vokako/quadro-3d-designer',
    ])
    await popup.close()

    const beforeZoom = await page.screenshot()
    await clickControl(page, 'viewport:zoom-in')
    const afterZoomIn = await page.screenshot()
    assert.notEqual(Buffer.compare(afterZoomIn, beforeZoom), 0, 'zoom in had no visual effect')
    await clickControl(page, 'viewport:zoom-out')
    const afterZoomOut = await page.screenshot()
    assert.notEqual(
      Buffer.compare(afterZoomOut, afterZoomIn),
      0,
      'zoom out had no visual effect',
    )

    // The color loop ends on "random", matching the fresh default and
    // covering WASM clock/random ID generation on object creation.
    await clickControl(page, 'viewport:arrow:+X')
    let current = await state(page)
    assert.equal(current.design.tubes.length, 1)
    const endpoint = current.design.connectors.find(
      connector => connector.id !== 'c_origin',
    )
    assert.ok(endpoint, 'missing new tube endpoint')
    await pickObject(page, endpoint.position, endpoint.id)
    for (const key of ['connector:diagonal', 'connector:curved']) {
      assert.ok((await state(page)).controls[key], `missing ${key}`)
    }
    await clickControl(page, 'connector:diagonal')
    assert.equal((await state(page)).diagonal, true)
    await clickControl(page, 'connector:diagonal')
    assert.equal((await state(page)).diagonal, false)
    await clickControl(page, 'connector:curved')
    assert.equal((await state(page)).curved, true)
    await clickControl(page, 'connector:curved')
    assert.equal((await state(page)).curved, false)
    await clickControl(page, 'undo')
    assert.equal((await state(page)).design.tubes.length, 0)
    await clickControl(page, 'redo')
    assert.equal((await state(page)).design.tubes.length, 1)

    assert.equal((await state(page)).partsCollapsed, false)
    await clickControl(page, 'parts:toggle')
    assert.equal((await state(page)).partsCollapsed, true)
    await clickControl(page, 'parts:toggle')
    assert.equal((await state(page)).partsCollapsed, false)

    const designBeforeClear = (await state(page)).design
    await clickControl(page, 'file:clear')
    assert.ok((await state(page)).controls['dialog:clear-cancel'])
    await clickControl(page, 'dialog:clear-cancel')
    assert.deepEqual((await state(page)).design, designBeforeClear)
    await clickControl(page, 'file:clear')
    await clickControl(page, 'dialog:clear-confirm')
    assert.equal((await state(page)).design.tubes.length, 0)
    assert.equal((await state(page)).design.connectors.length, 1)
  } finally {
    await closePage(info)
  }
}

async function testFileControls() {
  {
    const info = await openPage({ initScript: installSavePickerStub })
    try {
      const { page } = info
      await clickControl(page, 'file:new')
      await page.waitForFunction(
        () => window.__SAVE_CALLS__ === 1 && window.__WRITE_COUNT__ === 1,
      )
      assert.match((await state(page)).toast, /auto-saving to/i)
      assert.equal((await state(page)).controls['file:new'], undefined)
      await pickObject(page, [0, 0, 0], 'c_origin')
      await clickControl(page, 'viewport:arrow:+X')
      await page.waitForFunction(() => window.__WRITE_COUNT__ >= 2, { timeout: 3000 })
      assert.match(await page.evaluate(() => window.__WRITTEN__), /"tubes"/)
    } finally {
      await closePage(info)
    }
  }
  {
    const openedDesign = design(
      [tube('t_open', 'red', [0, 0, 0], [4, 0, 0, 0])],
      [connector('c_origin', [0, 0, 0]), connector('c_open', [350, 0, 0])],
    )
    const info = await openPage({
      initScript: installOpenPickerStub,
      initArg: JSON.stringify(openedDesign),
    })
    try {
      const { page } = info
      await clickControl(page, 'file:open')
      await page.waitForFunction(
        () => window.__QUADRO_TEST_STATE__.design.tubes.length === 1,
      )
      assert.equal(await page.evaluate(() => window.__OPEN_CALLS__), 1)
      assert.match((await state(page)).toast, /auto-saving to/i)
    } finally {
      await closePage(info)
    }
  }
  {
    const importedDesign = design(
      [tube('t_import', 'blue', [0, 0, 0], [4, 0, 0, 0])],
      [connector('c_origin', [0, 0, 0]), connector('c_import', [350, 0, 0])],
    )
    const info = await openPage()
    try {
      const { page } = info
      const chooserPromise = page.waitForEvent('filechooser')
      await clickControl(page, 'file:import')
      const chooser = await chooserPromise
      await chooser.setFiles({
        name: 'imported.json',
        mimeType: 'application/json',
        buffer: Buffer.from(JSON.stringify(importedDesign)),
      })
      await page.waitForFunction(
        () => window.__QUADRO_TEST_STATE__.design.tubes.length === 1,
      )
      assert.equal((await state(page)).design.tubes[0].id, 't_import')
      assert.match((await state(page)).toast, /Imported/)
    } finally {
      await closePage(info)
    }
  }
  {
    const info = await openPage({
      savedState: saved(
        design(
          [tube('t_export', 'red', [0, 0, 0], [4, 0, 0, 0])],
          [connector('c_origin', [0, 0, 0]), connector('c_export', [350, 0, 0])],
        ),
      ),
    })
    try {
      const { page } = info
      for (const [key, filename] of [
        ['file:export-qdf', 'design.qdf'],
        ['file:export-json', 'design.json'],
      ]) {
        const downloadPromise = page.waitForEvent('download')
        await clickControl(page, key)
        const download = await downloadPromise
        assert.equal(download.suggestedFilename(), filename)
      }
    } finally {
      await closePage(info)
    }
  }
}

async function testTubeControls() {
  const tubeDesign = design(
    [tube('t0', 'red', [0, 0, 0], [4, 0, 0, 0])],
    [connector('c0', [0, 0, 0]), connector('c1', [350, 0, 0])],
  )
  const info = await openPage({ savedState: saved(tubeDesign) })
  try {
    const { page } = info
    await pickObject(page, [175, 0, 0], 't0')
    for (const key of [
      'tube:color:red',
      'tube:color:green',
      'tube:color:blue',
      'tube:color:yellow',
      'tube:add-panel',
      'tube:add-slide',
      'tube:add-bridge',
      'tube:delete',
    ]) {
      assert.ok((await state(page)).controls[key], `missing ${key}`)
    }
    for (const color of Object.keys(COLOR_HEX)) {
      await clickControl(page, `tube:color:${color}`)
      assert.equal((await state(page)).design.tubes[0].color, color)
    }
    await clickControl(page, 'tube:add-panel')
    assert.equal((await state(page)).panelFirstTube, 't0')
    await clickControl(page, 'tube:add-slide')
    assert.equal((await state(page)).slideFirstTube, 't0')
    await clickControl(page, 'tube:add-bridge')
    assert.equal((await state(page)).bridgeFirstTube, 't0')
    await clickControl(page, 'tube:delete')
    assert.equal((await state(page)).design.tubes.length, 0)
  } finally {
    await closePage(info)
  }

  const curvedDesign = design(
    [
      tube('t_curve', 'red', [0, 0, 0], [4, 0, 0, 0], {
        curved: true,
        curveEnd: [0, 0, 1],
      }),
    ],
    [connector('c0', [0, 0, 0]), connector('c1', [400, 0, 400])],
  )
  const curved = await openPage({ savedState: saved(curvedDesign) })
  try {
    const { page } = curved
    await pickObject(page, [283, 0, 117], 't_curve')
    const before = (await state(page)).design.tubes[0].curveEnd
    await clickControl(page, 'tube:rotate-left')
    const left = (await state(page)).design.tubes[0].curveEnd
    assert.notDeepEqual(left, before)
    await clickControl(page, 'tube:rotate-right')
    const right = (await state(page)).design.tubes[0].curveEnd
    assert.notDeepEqual(right, left)
  } finally {
    await closePage(curved)
  }
}

async function testCreationFlows() {
  {
    const panelInput = design(
      [
        tube('tx', 'red', [0, 0, 0], [4, 0, 0, 0]),
        tube('ty', 'green', [0, 0, 0], [0, 4, 0, 0]),
        tube('ty2', 'blue', [400, 0, 0], [0, 4, 0, 0]),
        tube('tx2', 'yellow', [0, 400, 0], [4, 0, 0, 0]),
      ],
      [],
    )
    const info = await openPage({
      savedState: saved(panelInput, 'random', 35),
    })
    try {
      const { page } = info
      await pickObject(page, [175, 0, 0], 'tx')
      await clickControl(page, 'tube:add-panel')
      assert.equal((await state(page)).panelFirstTube, 'tx')
      await pickObject(page, [0, 175, 0], 'ty', { expectSelected: false })
      await page.waitForFunction(
        () => window.__QUADRO_TEST_STATE__.design.panels.length === 1,
      )
    } finally {
      await closePage(info)
    }
  }

  {
    const slideInput = design(
      [
        tube('top', 'red', [0, 400, 0], [4, 0, 0, 0]),
        tube('handle', 'blue', [0, 0, 0], [0, 4, 0, 0]),
      ],
      [],
    )
    const info = await openPage({
      savedState: saved(slideInput, 'random', 35),
    })
    try {
      const { page } = info
      await pickObject(page, [175, 400, 0], 'top')
      await clickControl(page, 'tube:add-slide')
      assert.equal((await state(page)).slideFirstTube, 'top')
      await pickObject(page, [0, 175, 0], 'handle', { expectSelected: false })
      await page.waitForFunction(
        () => window.__QUADRO_TEST_STATE__.design.slides.length === 1,
      )
    } finally {
      await closePage(info)
    }
  }

  {
    const bridgeInput = design(
      [
        tube('a', 'red', [0, 0, 0], [4, 0, 0, 0]),
        tube('b', 'blue', [0, 400, 0], [4, 0, 0, 0]),
      ],
      [],
    )
    const info = await openPage({
      savedState: saved(bridgeInput, 'random', 35),
    })
    try {
      const { page } = info
      await pickObject(page, [175, 0, 0], 'a')
      await clickControl(page, 'tube:add-bridge')
      assert.equal((await state(page)).bridgeFirstTube, 'a')
      await pickObject(page, [175, 400, 0], 'b', { expectSelected: false })
      await page.waitForFunction(
        () => window.__QUADRO_TEST_STATE__.design.bridges.length === 1,
      )
    } finally {
      await closePage(info)
    }
  }

  {
    const tubeInput = design(
      [tube('base', 'red', [0, 0, 0], [4, 0, 0, 0])],
      [connector('c_origin', [0, 0, 0]), connector('c_end', [400, 0, 0])],
    )
    const info = await openPage({
      savedState: saved(tubeInput, 'random', 35),
    })
    try {
      const { page } = info
      await pickObject(page, [400, 0, 0], 'c_end')
      await clickControl(page, 'connector:curved')
      const arrow = Object.keys((await state(page)).controls)
        .find(key => key.startsWith('viewport:arrow:') && key !== 'viewport:arrow:+X')
      assert.ok(arrow, 'no free connector arrow')
      await clickControl(page, arrow)
      await page.waitForFunction(
        () => window.__QUADRO_TEST_STATE__.design.tubes.length === 2,
      )
      assert.equal((await state(page)).design.tubes[1].curved, true)
    } finally {
      await closePage(info)
    }
  }

  {
    const tubeInput = design(
      [tube('base', 'red', [0, 0, 0], [4, 0, 0, 0])],
      [connector('c_origin', [0, 0, 0]), connector('c_end', [400, 0, 0])],
    )
    const info = await openPage({
      savedState: saved(tubeInput, 'random', 35),
    })
    try {
      const { page } = info
      await pickObject(page, [400, 0, 0], 'c_end')
      await clickControl(page, 'connector:diagonal')
      const arrow = Object.keys((await state(page)).controls)
        .find(key => key.startsWith('viewport:arrow:') && key.includes('+Y')) ||
        Object.keys((await state(page)).controls)
          .find(key => key.startsWith('viewport:arrow:') && key.includes('+Z'))
      assert.ok(arrow, 'no diagonal connector arrow')
      await clickControl(page, arrow)
      await page.waitForFunction(
        () => window.__QUADRO_TEST_STATE__.design.corners.length === 1,
      )
    } finally {
      await closePage(info)
    }
  }
}

async function testDerivedObjectControls() {
  {
    const cornerDesign = design([], [], {
      corners: [{
        id: 'k0',
        jointPos: [0, 0, 0],
        socketPos: [60, 60, 0],
        dir: [0.7071067811865476, 0.7071067811865476, 0],
      }],
    })
    const info = await openPage({ savedState: saved(cornerDesign) })
    try {
      const { page } = info
      await pickObject(page, [30, 30, 0], 'k0')
      await clickControl(page, 'corner:flip')
      assert.equal((await state(page)).toast, 'toast.attachTubeFirst')
      await clickControl(page, 'corner:delete')
      assert.equal((await state(page)).design.corners.length, 0)
    } finally {
      await closePage(info)
    }
  }
  {
    const cornerDesign = design(
      [tube(
        't_diag',
        'red',
        [58.578643762690504, 58.578643762690504, 400],
        [2.8284271247461903, 2.8284271247461903, 0, 0],
      )],
      [],
      {
        corners: [{
          id: 'k0',
          jointPos: [0, 0, 400],
          socketPos: [58.578643762690504, 58.578643762690504, 400],
          dir: [0.7071067811865476, 0.7071067811865476, 0],
        }],
      },
    )
    const info = await openPage({ savedState: saved(cornerDesign) })
    try {
      const { page } = info
      await pickObject(page, [29, 29, 400], 'k0')
      const before = (await state(page)).design.corners[0]
      await clickControl(page, 'corner:flip')
      assert.notDeepEqual((await state(page)).design.corners[0], before)
    } finally {
      await closePage(info)
    }
  }

  {
    const slideDesign = design(
      [
        tube('top', 'red', [-500, 0, 0], [4, 0, 0, 0]),
        tube('handle', 'blue', [-500, 0, 0], [0, 4, 0, 0]),
      ],
      [],
      {
        slides: [{
          id: 'sl0',
          topTubeId: 'top',
          handleTubeId: 'handle',
          color: '#e53e3e',
        }],
      },
    )
    const info = await openPage({ savedState: saved(slideDesign) })
    try {
      const { page } = info
      await pickObject(page, [-325, 117, 650], 'sl0')
      for (const [color, hex] of Object.entries(COLOR_HEX)) {
        await clickControl(page, `slide:color:${color}`)
        assert.equal((await state(page)).design.slides[0].color, hex)
      }
      await clickControl(page, 'slide:flip')
      assert.equal((await state(page)).design.slides[0].flip, true)
      await clickControl(page, 'slide:delete')
      assert.equal((await state(page)).design.slides.length, 0)
    } finally {
      await closePage(info)
    }
  }

  {
    const bridgeDesign = design(
      [
        tube('a', 'red', [0, 0, 0], [4, 0, 0, 0]),
        tube('b', 'blue', [0, 400, 0], [4, 0, 0, 0]),
      ],
      [],
      {
        bridges: [{
          id: 'br0',
          tubeAId: 'a',
          tubeBId: 'b',
          color: '#e53e3e',
        }],
      },
    )
    const info = await openPage({ savedState: saved(bridgeDesign) })
    try {
      const { page } = info
      await pickObject(page, [200, 80, 0], 'br0')
      for (const [color, hex] of Object.entries(COLOR_HEX)) {
        await clickControl(page, `bridge:color:${color}`)
        assert.equal((await state(page)).design.bridges[0].color, hex)
      }
      await clickControl(page, 'bridge:delete')
      assert.equal((await state(page)).design.bridges.length, 0)
    } finally {
      await closePage(info)
    }
  }

  {
    const panelDesign = design([], [], {
      panels: [{
        id: 'p0',
        corners: [[0, 0, 0], [400, 0, 0], [400, 400, 0], [0, 400, 0]],
        color: '#e53e3e',
        material: 'solid',
      }],
    })
    const info = await openPage({ savedState: saved(panelDesign) })
    try {
      const { page } = info
      await pickObject(page, [200, 200, 0], 'p0')
      for (const color of ['red', 'green', 'blue', 'yellow']) {
        await clickControl(page, `panel:color:${color}`)
        assert.equal((await state(page)).design.panels[0].color, COLOR_HEX[color])
      }
      for (const material of [
        'solid',
        'glass',
        'net',
        'climb',
        'mirror',
        'rainbow',
        'trampoline',
      ]) {
        await clickControl(page, `panel:material:${material}`)
        assert.equal((await state(page)).design.panels[0].material, material)
      }
      await clickControl(page, 'panel:material:rainbow')
      await clickControl(page, 'panel:rainbow-direction')
      assert.equal((await state(page)).design.panels[0].rainbowVertical, true)
      await clickControl(page, 'panel:flip')
      assert.equal((await state(page)).design.panels[0].normalFlip, true)
      await clickControl(page, 'panel:delete')
      assert.equal((await state(page)).design.panels.length, 0)
    } finally {
      await closePage(info)
    }
  }
}

async function testSelectionAndPartsControls() {
  const pair = design(
    [
      tube('t0', 'red', [0, 0, 0], [4, 0, 0, 0]),
      tube('t1', 'blue', [0, 400, 0], [4, 0, 0, 0]),
    ],
    [
      connector('c0', [0, 0, 0]),
      connector('c1', [350, 0, 0]),
      connector('c2', [0, 400, 0]),
      connector('c3', [350, 400, 0]),
    ],
  )
  {
    const info = await openPage({ savedState: saved(pair) })
    try {
      const { page } = info
      await pickObject(page, [175, 0, 0], 't0')
      const current = await state(page)
      assert.ok(current.controls['viewport:pivot'])
      assert.ok(current.controls['viewport:delete'])
      const beforePivot = await page.screenshot()
      await clickControl(page, 'viewport:pivot')
      const afterPivot = await page.screenshot()
      assert.notEqual(Buffer.compare(beforePivot, afterPivot), 0, 'pivot had no effect')
      await clickControl(page, 'viewport:delete')
      assert.equal((await state(page)).design.tubes.length, 1)
    } finally {
      await closePage(info)
    }
  }
  {
    const info = await openPage({ savedState: saved(pair) })
    try {
      const { page } = info
      await pickObject(page, [175, 0, 0], 't0')
      await page.keyboard.down('Shift')
      await pickObject(page, [175, 400, 0], 't1', { expectSelected: false })
      await page.keyboard.up('Shift')
      assert.deepEqual((await state(page)).selectedIds.sort(), ['t0', 't1'])
      await clickControl(page, 'selection:delete')
      assert.equal((await state(page)).design.tubes.length, 0)
    } finally {
      await closePage(info)
    }
  }
  {
    const info = await openPage({ savedState: saved(pair) })
    try {
      const { page } = info
      await clickControl(page, 'parts:tube:35', { scrollRegion: 'parts' })
      assert.deepEqual(
        [...(await state(page)).highlightedIds].sort(),
        ['t0', 't1'],
      )
      await clickControl(page, 'parts:tube-color:35:red', { scrollRegion: 'parts' })
      assert.deepEqual((await state(page)).highlightedIds, ['t0'])
      const connectorKeys = Object.keys((await state(page)).controls)
        .filter(key => key.startsWith('parts:connector:'))
      assert.ok(connectorKeys.length > 0, 'connector part rows missing')
      for (const key of connectorKeys) {
        await clickControl(page, key, { scrollRegion: 'parts' })
        assert.ok((await state(page)).highlightedIds.length > 0, `${key} did not highlight`)
      }
    } finally {
      await closePage(info)
    }
  }
  {
    const partsDesign = design(
      pair.tubes,
      pair.connectors,
      {
        panels: [{
          id: 'p_parts',
          corners: [[0, 0, 0], [400, 0, 0], [400, 400, 0], [0, 400, 0]],
          color: COLOR_HEX.green,
          material: 'solid',
        }],
        corners: [{
          id: 'k_parts',
          jointPos: [0, 400, 0],
          socketPos: [60, 460, 0],
          dir: [0.7071067811865476, 0.7071067811865476, 0],
        }],
      },
    )
    const info = await openPage({ savedState: saved(partsDesign) })
    try {
      const { page } = info
      const panelKey = Object.keys((await state(page)).controls)
        .find(key => key.startsWith('parts:panel:') && !key.startsWith('parts:panel-color:'))
      const panelColorKey = Object.keys((await state(page)).controls)
        .find(key => key.startsWith('parts:panel-color:'))
      assert.ok(panelKey, 'panel part group missing')
      assert.ok(panelColorKey, 'panel color row missing')
      await clickControl(page, panelKey, { scrollRegion: 'parts' })
      assert.ok((await state(page)).highlightedIds.includes('p_parts'))
      await clickControl(page, panelColorKey, { scrollRegion: 'parts' })
      assert.deepEqual((await state(page)).highlightedIds, [])
      await clickControl(page, panelColorKey, { scrollRegion: 'parts' })
      assert.ok((await state(page)).highlightedIds.includes('p_parts'))
      await clickControl(page, 'parts:corner', { scrollRegion: 'parts' })
      assert.ok((await state(page)).highlightedIds.includes('k_parts'))
    } finally {
      await closePage(info)
    }
  }
}

async function testMobileControls() {
  const info = await openPage({
    viewport: MOBILE,
    initScript: installSavePickerStub,
  })
  try {
    const { page } = info
    await clickControl(page, 'color:green')
    assert.equal((await state(page)).selectedColor, 'green')
    await clickControl(page, 'length:15')
    assert.equal((await state(page)).selectedLength, 15)
    await clickControl(page, 'file:new')
    await page.waitForFunction(() => window.__SAVE_CALLS__ === 1)
    await clickControl(page, 'file:clear', { scrollRegion: 'toolbar' })
    assert.ok((await state(page)).controls['dialog:clear-cancel'])
    await clickControl(page, 'dialog:clear-cancel')
    assert.equal((await state(page)).partsCollapsed, true)
    await clickControl(page, 'parts:toggle')
    assert.equal((await state(page)).partsCollapsed, false)
  } finally {
    await closePage(info)
  }
}

async function testHighDpiControls() {
  const onDesign = design(
    [tube('t0', 'red', [0, 0, 0], [4, 0, 0, 0])],
    [connector('c0', [0, 0, 0]), connector('c1', [350, 0, 0])],
  )
  for (const deviceScaleFactor of [1.25, 1.5, 2]) {
    const info = await openPage({
      deviceScaleFactor,
      savedState: saved(onDesign),
    })
    try {
      const { page } = info
      const mapping = await canvasMapping(page)
      assert.equal(
        mapping.canvasWidth,
        Math.round(mapping.cssWidth * deviceScaleFactor),
        `canvas width at DPR ${deviceScaleFactor}`,
      )
      assert.equal(
        mapping.canvasHeight,
        Math.round(mapping.cssHeight * deviceScaleFactor),
        `canvas height at DPR ${deviceScaleFactor}`,
      )
      assert.ok(Math.abs(mapping.scaleX - 1) < 0.001, `x scale at DPR ${deviceScaleFactor}`)
      assert.ok(Math.abs(mapping.scaleY - 1) < 0.001, `y scale at DPR ${deviceScaleFactor}`)
      await clickControl(page, 'color:green')
      assert.equal((await state(page)).selectedColor, 'green')
      await clickControl(page, 'length:15')
      assert.equal((await state(page)).selectedLength, 15)
      await pickObject(page, [175, 0, 0], 't0')
      await clickControl(page, 'tube:color:blue')
      assert.equal((await state(page)).design.tubes[0].color, 'blue')
    } finally {
      await closePage(info)
    }
  }
}

async function testConnectorVisualParity() {
  const connectorDesign = design(
    [tube('t_vertical', 'blue', [0, 0, 0], [0, 4, 0, 0])],
    [connector('c_origin', [0, 0, 0]), connector('c_top', [0, 400, 0])],
  )
  const info = await openPage({
    savedState: saved(connectorDesign, 'blue', 35),
  })
  try {
    const { page } = info
    const current = await state(page)
    const bounds = current.controls.viewport
    const viewport = {
      left: bounds.left,
      top: bounds.top,
      width: bounds.right - bounds.left,
      height: bounds.bottom - bounds.top,
    }
    const camera = cameraFor(viewport)
    const projected = project(
      viewport,
      camera,
      [0, 400, 0],
    )
    const point = await logicalToCss(page, projected)
    const bottomPoint = await logicalToCss(
      page,
      project(viewport, camera, [0, 0, 0]),
    )
    const clip = {
      x: Math.round(point.x - 90),
      y: Math.round(point.y - 90),
      width: 180,
      height: 180,
    }
    const actualDir = resolve(repoRoot, 'tests/ui/actual-rust')
    mkdirSync(actualDir, { recursive: true })

    await page.mouse.move(point.x, point.y)
    await page.waitForTimeout(300)
    const hoverPath = resolve(actualDir, 'connector-hover.png')
    await page.screenshot({ path: hoverPath, clip })

    await page.mouse.click(point.x, point.y)
    await page.waitForTimeout(400)
    const arrowsPath = resolve(actualDir, 'connector-arrows.png')
    await page.screenshot({ path: arrowsPath, clip })
    const arrowKeys = Object.keys((await state(page)).controls)
      .filter(key => key.startsWith('viewport:arrow:'))
    assert.ok(arrowKeys.length > 0, 'clicked connector did not expose direction arrows')

    const plusY = await visualRect(page, 'viewport:arrow:+Y')
    assert.ok(plusY, 'missing +Y arrow control')
    await page.mouse.move(
      (plusY.left + plusY.right) / 2,
      (plusY.top + plusY.bottom) / 2,
    )
    await page.waitForTimeout(300)
    const arrowHoverPath = resolve(actualDir, 'connector-arrow-hover.png')
    await page.screenshot({ path: arrowHoverPath, clip })

    await page.mouse.move(point.x, point.y)
    await page.waitForTimeout(250)
    await page.mouse.click(point.x, point.y)
    await page.waitForTimeout(300)
    assert.deepEqual(
      Object.keys((await state(page)).controls)
        .filter(key => key.startsWith('viewport:arrow:')),
      [],
      'second connector click did not close direction arrows',
    )
    await page.mouse.click(point.x, point.y)
    await page.waitForTimeout(400)
    const reopenedPath = resolve(actualDir, 'connector-arrows-reopened.png')
    await page.screenshot({ path: reopenedPath, clip })
    assert.ok(Object.keys((await state(page)).controls).some(
      key => key.startsWith('viewport:arrow:'),
    ), 'third connector click did not reopen direction arrows')

    await page.mouse.click(bottomPoint.x, bottomPoint.y)
    await page.waitForTimeout(350)
    assert.equal((await state(page)).selectedId, 'c_origin')
    await page.mouse.move(point.x, point.y)
    await page.mouse.down()
    await page.mouse.move(point.x + 5, point.y + 5)
    await page.mouse.up()
    await page.waitForTimeout(350)
    assert.equal((await state(page)).selectedId, 'c_top')
    const fromBottomPath = resolve(actualDir, 'connector-arrows-from-bottom.png')
    await page.screenshot({ path: fromBottomPath, clip })

    assertCropMismatch('connector-hover.png', hoverPath, 0.5, 'connector-hover.diff.png')
    assertCropMismatch('connector-arrows.png', arrowsPath, 2.5, 'connector-arrows.diff.png')
    assertCropMismatch(
      'connector-arrow-hover.png',
      arrowHoverPath,
      2.5,
      'connector-arrow-hover.diff.png',
    )
    assertCropMismatch(
      'connector-arrows.png',
      reopenedPath,
      2.5,
      'connector-arrows-reopened.diff.png',
    )
    assertCropMismatch(
      'connector-arrows.png',
      fromBottomPath,
      2.5,
      'connector-arrows-from-bottom.diff.png',
    )
  } finally {
    await closePage(info)
  }
}

async function testDuplicateIdRepair() {
  const duplicated = design(
    [tube('t_1000000', 'blue', [0, 0, 0], [0, 4, 0, 0])],
    [connector('c_dup', [0, 0, 0]), connector('c_dup', [0, 400, 0])],
  )
  const info = await openPage({
    savedState: saved(duplicated, 'blue', 35),
  })
  try {
    const { page } = info
    const current = await state(page)
    const connectorIds = current.design.connectors.map(item => item.id)
    assert.equal(new Set(connectorIds).size, connectorIds.length, 'duplicate connector IDs remain')
    const stored = await page.evaluate(() =>
      JSON.parse(localStorage.getItem('quadro-autosave')),
    )
    const storedIds = stored.design.connectors.map(item => item.id)
    assert.equal(new Set(storedIds).size, storedIds.length, 'cached design was not repaired')
    const top = current.design.connectors.find(item => item.position[1] === 400)
    assert.ok(top, 'top connector missing after normalization')

    const bounds = current.controls.viewport
    const viewport = {
      left: bounds.left,
      top: bounds.top,
      width: bounds.right - bounds.left,
      height: bounds.bottom - bounds.top,
    }
    const projected = project(viewport, cameraFor(viewport), top.position)
    const point = await logicalToCss(page, projected)
    await page.mouse.click(point.x, point.y)
    await page.waitForTimeout(400)
    assert.equal((await state(page)).selectedId, top.id)
    assert.ok(Object.keys((await state(page)).controls).some(
      key => key.startsWith('viewport:arrow:'),
    ), 'repaired connector did not open direction arrows')

    const actualDir = resolve(repoRoot, 'tests/ui/actual-rust')
    const repairedPath = resolve(actualDir, 'connector-arrows-repaired.png')
    await page.screenshot({
      path: repairedPath,
      clip: {
        x: Math.round(point.x - 90),
        y: Math.round(point.y - 90),
        width: 180,
        height: 180,
      },
    })
    assertCropMismatch(
      'connector-arrows.png',
      repairedPath,
      2.5,
      'connector-arrows-repaired.diff.png',
    )

    const bottom = current.design.connectors.find(item => item.position[1] === 0)
    assert.ok(bottom, 'bottom connector missing after normalization')
    const bottomPoint = await logicalToCss(
      page,
      project(viewport, cameraFor(viewport), bottom.position),
    )
    await page.mouse.click(bottomPoint.x, bottomPoint.y)
    await page.waitForTimeout(300)
    await clickControl(page, 'viewport:arrow:+X')
    await page.waitForFunction(
      () => window.__QUADRO_TEST_STATE__.design.tubes.length === 2,
    )
    const allIds = [
      ...(await state(page)).design.tubes.map(item => item.id),
      ...(await state(page)).design.connectors.map(item => item.id),
    ]
    assert.equal(new Set(allIds).size, allIds.length, 'new object collided after reload')
    assert.notEqual((await state(page)).design.tubes[1].id, 't_1000000')
  } finally {
    await closePage(info)
  }
}

try {
  await testRootControls()
  console.log('visible root controls: PASS')
  await testFileControls()
  console.log('visible file controls: PASS')
  await testTubeControls()
  console.log('visible tube controls: PASS')
  await testCreationFlows()
  console.log('visible creation flows: PASS')
  await testDerivedObjectControls()
  console.log('visible corner/slide/bridge/panel controls: PASS')
  await testSelectionAndPartsControls()
  console.log('visible selection/parts controls: PASS')
  await testMobileControls()
  console.log('visible mobile controls: PASS')
  await testHighDpiControls()
  console.log('visible high-DPI controls: PASS')
  await testConnectorVisualParity()
  console.log('connector hover/arrow visual parity: PASS')
  await testDuplicateIdRepair()
  console.log('duplicate ID repair: PASS')
  console.log('Rust browser visible-click matrix: PASS')
} finally {
  await browser.close()
}
