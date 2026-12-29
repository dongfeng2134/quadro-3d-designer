import assert from 'node:assert/strict'
import test from 'node:test'
import { OrthographicCamera } from 'three'
import type { SelectionCandidate } from '../src/utils/designOperations.ts'
import {
  projectSelectionPoints,
  rectsIntersect,
  selectCandidatesInRect,
  type ScreenRect,
  type ScreenViewport,
} from '../src/utils/marqueeSelection.ts'

const viewport: ScreenViewport = { left: 100, top: 50, width: 200, height: 200 }

function camera() {
  const result = new OrthographicCamera(-1, 1, 1, -1, 0.1, 100)
  result.position.set(0, 0, 5)
  result.lookAt(0, 0, 0)
  result.updateProjectionMatrix()
  result.updateMatrixWorld()
  return result
}

test('projects QDF selection points into viewport pixels', () => {
  const bounds = projectSelectionPoints(
    [[-500, -500, 0], [500, 500, 0]],
    camera(),
    viewport,
  )
  assert.deepEqual(bounds, { left: 150, top: 100, right: 250, bottom: 200 })
})

test('rectangle intersection distinguishes contained, partial, and disjoint bounds', () => {
  const selection: ScreenRect = { left: 160, top: 120, right: 220, bottom: 180 }
  const contained = { left: 170, top: 130, right: 190, bottom: 150 }
  const partial = { left: 210, top: 170, right: 240, bottom: 200 }
  const disjoint = { left: 230, top: 190, right: 260, bottom: 220 }
  assert.equal(rectsIntersect(contained, selection), true)
  assert.equal(rectsIntersect(partial, selection), true)
  assert.equal(rectsIntersect(disjoint, selection), false)
})

test('marquee selection returns only intersecting candidate objects', () => {
  const candidates: SelectionCandidate[] = [
    { id: 'contained', points: [[0, 0, 0]] },
    { id: 'partial', points: [[700, 0, 0]] },
    { id: 'outside', points: [[1000, 0, 0]] },
  ]
  const selected = selectCandidatesInRect(
    candidates,
    camera(),
    viewport,
    { left: 180, top: 120, right: 270, bottom: 180 },
  )
  assert.deepEqual(selected, ['contained', 'partial'])
})
