import { expect, test, type Page } from '@playwright/test'
import { PerspectiveCamera, Vector3 } from 'three'
import type { Design } from '../src/utils/types'
import { SCALE } from '../src/utils/types'

type Point = [number, number, number]
interface ScreenPoint { x: number; y: number }
interface ScreenRect { left: number; top: number; right: number; bottom: number }
interface CanvasBox { x: number; y: number; width: number; height: number }

const design: Design = {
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

const points: Record<string, Point[]> = {
  t_a: [[-300, 0, -300], [-100, 0, -300], [100, 0, -300]],
  c_a1: [[-300, 0, -300]],
  c_a2: [[100, 0, -300]],
  t_b: [[300, 300, 300], [300, 300, 500], [300, 300, 700]],
  c_b1: [[300, 300, 300]],
  c_b2: [[300, 300, 700]],
}

async function openDesigner(page: Page) {
  await page.addInitScript((value: Design) => {
    localStorage.setItem('quadro-autosave', JSON.stringify({
      design: value,
      selectedColor: 'random',
      selectedLength: 35,
    }))
    localStorage.setItem('quadro-lang', 'en')
  }, design)
  await page.goto('/')
  await expect(page.locator('canvas')).toBeVisible()
  await page.waitForTimeout(250)
}

async function canvasBox(page: Page): Promise<CanvasBox> {
  const box = await page.locator('canvas').boundingBox()
  if (!box) throw new Error('Canvas is not visible')
  return box
}

function cameraFor(box: CanvasBox) {
  const camera = new PerspectiveCamera(50, box.width / box.height, 0.1, 2000)
  camera.position.set(2, 1.5, 2)
  camera.lookAt(0, 0, 0)
  camera.updateProjectionMatrix()
  camera.updateMatrixWorld()
  return camera
}

function projectPoint(box: CanvasBox, camera: PerspectiveCamera, point: Point): ScreenPoint {
  const projected = new Vector3(point[0] * SCALE, point[1] * SCALE, point[2] * SCALE).project(camera)
  return {
    x: box.x + (projected.x + 1) * box.width / 2,
    y: box.y + (1 - projected.y) * box.height / 2,
  }
}

function boundsFor(box: CanvasBox, camera: PerspectiveCamera, ids: string[], margin = 8): ScreenRect {
  const projected = ids.flatMap(id => points[id].map(point => projectPoint(box, camera, point)))
  return {
    left: Math.max(box.x, Math.min(...projected.map(point => point.x)) - margin),
    top: Math.max(box.y, Math.min(...projected.map(point => point.y)) - margin),
    right: Math.min(box.x + box.width, Math.max(...projected.map(point => point.x)) + margin),
    bottom: Math.min(box.y + box.height, Math.max(...projected.map(point => point.y)) + margin),
  }
}

async function dragRect(page: Page, rect: ScreenRect, modifiers: string[] = []) {
  for (const modifier of modifiers) await page.keyboard.down(modifier)
  await page.mouse.move(rect.left, rect.top)
  await page.mouse.down()
  await page.mouse.move((rect.left + rect.right) / 2, (rect.top + rect.bottom) / 2, { steps: 3 })
  await page.mouse.move(rect.right, rect.bottom, { steps: 3 })
  await page.mouse.up()
  for (const modifier of modifiers) await page.keyboard.up(modifier)
}

async function readPositions(page: Page) {
  return page.evaluate(() => {
    const saved = JSON.parse(localStorage.getItem('quadro-autosave') ?? '{}')
    return saved.design.tubes.map((tube: { id: string; position: Point }) => ({
      id: tube.id,
      position: tube.position,
    }))
  })
}

async function selectedCount(page: Page) {
  const label = await page.getByRole('button', { name: /Delete \d+ items/ }).textContent()
  const match = label?.match(/Delete (\d+) items/)
  if (!match) throw new Error(`Could not read selection count from "${label}"`)
  return Number(match[1])
}

function selectionCenter(box: CanvasBox, camera: PerspectiveCamera): ScreenPoint {
  const all = Object.values(points).flat()
  const min = [Infinity, Infinity, Infinity]
  const max = [-Infinity, -Infinity, -Infinity]
  for (const point of all) {
    for (let axis = 0; axis < 3; axis++) {
      min[axis] = Math.min(min[axis], point[axis])
      max[axis] = Math.max(max[axis], point[axis])
    }
  }
  return projectPoint(box, camera, [
    (min[0] + max[0]) / 2,
    (min[1] + max[1]) / 2,
    (min[2] + max[2]) / 2,
  ])
}

function normalizedDirection(from: ScreenPoint, to: ScreenPoint): ScreenPoint {
  const dx = to.x - from.x
  const dy = to.y - from.y
  const length = Math.hypot(dx, dy)
  return { x: dx / length, y: dy / length }
}

async function dragGizmoY(page: Page, box: CanvasBox, camera: PerspectiveCamera, touch = false) {
  const center = selectionCenter(box, camera)
  const projectedUp = projectPoint(box, camera, [0, 1000, 0])
  const projectedOrigin = projectPoint(box, camera, [0, 0, 0])
  const direction = normalizedDirection(projectedOrigin, projectedUp)
  const start = { x: center.x + direction.x * 24, y: center.y + direction.y * 24 }
  const end = { x: center.x + direction.x * 62, y: center.y + direction.y * 62 }
  if (!touch) {
    await page.mouse.move(start.x, start.y)
    await page.mouse.down()
    await page.mouse.move((start.x + end.x) / 2, (start.y + end.y) / 2, { steps: 3 })
    await page.mouse.move(end.x, end.y, { steps: 3 })
    await page.mouse.up()
  }
  return { start, end }
}

test('mouse marquee selects and Shift-drag adds more objects', async ({ page }) => {
  await openDesigner(page)
  const box = await canvasBox(page)
  const camera = cameraFor(box)

  await dragRect(page, boundsFor(box, camera, ['t_a', 'c_a1', 'c_a2']))
  const firstCount = await selectedCount(page)
  expect(firstCount).toBeGreaterThan(1)
  expect(firstCount).toBeLessThan(6)

  await dragRect(page, boundsFor(box, camera, ['t_b', 'c_b1', 'c_b2']), ['Shift'])
  await expect(page.getByRole('button', { name: 'Delete 6 items' })).toBeVisible()
})

test('gizmo drag is not captured by marquee, snaps to 10 cm, and commits one undo step', async ({ page }) => {
  await openDesigner(page)
  const box = await canvasBox(page)
  const camera = cameraFor(box)
  const before = await readPositions(page)

  await dragRect(page, boundsFor(box, camera, Object.keys(points), 12))
  await expect(page.getByRole('button', { name: 'Delete 6 items' })).toBeVisible()
  await dragGizmoY(page, box, camera)

  await expect.poll(async () => (await readPositions(page))[0].position[1]).not.toBe(before[0].position[1])
  const after = await readPositions(page)
  const deltaY = after[0].position[1] - before[0].position[1]
  expect(deltaY).toBeGreaterThan(0)
  expect(deltaY % 100).toBe(0)
  await expect(page.getByRole('button', { name: 'Delete 6 items' })).toBeVisible()

  await page.keyboard.press('Control+z')
  await expect.poll(async () => JSON.stringify(await readPositions(page))).toBe(JSON.stringify(before))
  await expect(page.getByRole('button', { name: /Undo/ })).toBeDisabled()

  await page.keyboard.press('Control+y')
  await expect.poll(async () => JSON.stringify(await readPositions(page))).toBe(JSON.stringify(after))
  await expect(page.getByRole('button', { name: /Redo/ })).toBeDisabled()
})

test('right-drag rotates the camera without changing selection or design', async ({ page }) => {
  await openDesigner(page)
  const box = await canvasBox(page)
  const camera = cameraFor(box)
  const before = await readPositions(page)

  await dragRect(page, boundsFor(box, camera, Object.keys(points), 12))
  await expect(page.getByRole('button', { name: 'Delete 6 items' })).toBeVisible()
  const screenshotBefore = await page.locator('canvas').screenshot()

  const start = { x: box.x + box.width * 0.7, y: box.y + box.height * 0.2 }
  await page.mouse.move(start.x, start.y)
  await page.mouse.down({ button: 'right' })
  await page.mouse.move(start.x + 80, start.y + 50, { steps: 5 })
  await page.mouse.up({ button: 'right' })

  const screenshotAfter = await page.locator('canvas').screenshot()
  expect(screenshotAfter.equals(screenshotBefore)).toBe(false)
  await expect(page.getByRole('button', { name: 'Delete 6 items' })).toBeVisible()
  expect(JSON.stringify(await readPositions(page))).toBe(JSON.stringify(before))
})

test('touch box-select mode adds selections and can drag the gizmo', async ({ browser }) => {
  const context = await browser.newContext({
    baseURL: 'http://127.0.0.1:5199',
    viewport: { width: 1024, height: 768 },
    hasTouch: true,
    isMobile: true,
  })
  const page = await context.newPage()
  try {
    await openDesigner(page)
    const box = await canvasBox(page)
    const camera = cameraFor(box)
    const cdp = await context.newCDPSession(page)
    const touchDrag = async (
      from: ScreenPoint,
      to: ScreenPoint,
      afterStart?: () => Promise<void>,
    ) => {
      await cdp.send('Input.dispatchTouchEvent', {
        type: 'touchStart',
        touchPoints: [{ x: from.x, y: from.y, id: 1 }],
      })
      if (afterStart) await afterStart()
      for (let step = 1; step <= 5; step++) {
        await cdp.send('Input.dispatchTouchEvent', {
          type: 'touchMove',
          touchPoints: [{
            x: from.x + (to.x - from.x) * step / 5,
            y: from.y + (to.y - from.y) * step / 5,
            id: 1,
          }],
        })
      }
      await cdp.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] })
    }

    await page.getByRole('button', { name: 'Box select' }).click()
    const first = boundsFor(box, camera, ['t_a', 'c_a1', 'c_a2'])
    await touchDrag({ x: first.left, y: first.top }, { x: first.right, y: first.bottom })
    const firstCount = await selectedCount(page)
    expect(firstCount).toBeGreaterThan(1)
    expect(firstCount).toBeLessThan(6)

    const second = boundsFor(box, camera, ['t_b', 'c_b1', 'c_b2'])
    await touchDrag({ x: second.left, y: second.top }, { x: second.right, y: second.bottom })
    await expect(page.getByRole('button', { name: 'Delete 6 items' })).toBeVisible()

    const before = await readPositions(page)
    const { start, end } = await dragGizmoY(page, box, camera, true)
    await touchDrag(start, end, async () => {
      expect(await page.evaluate(() => document.documentElement.dataset.quadroTransformDragging)).toBe('true')
    })
    expect(await page.evaluate(() => document.documentElement.dataset.quadroTransformDragging)).toBe('false')
    await expect.poll(async () => (await readPositions(page))[0].position[1]).not.toBe(before[0].position[1])
    await expect(page.getByRole('button', { name: 'Delete 6 items' })).toBeVisible()
  } finally {
    await context.close()
  }
})
