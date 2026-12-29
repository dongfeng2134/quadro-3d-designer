import assert from 'node:assert/strict'
import test from 'node:test'
import type { Connector, Design, Slide, Tube } from '../src/utils/types.ts'
import {
  getMoveClosureIds,
  getSelectionCandidates,
  getSelectionCenter,
  snapTranslationDelta,
  translateSelection,
} from '../src/utils/designOperations.ts'

function connector(id: string, position: [number, number, number]): Connector {
  return {
    id,
    type: 1,
    position,
    direction: [4, 0, 0, 0],
    visible: true,
    bitmask: 4095,
    id1: 0,
    id2: 0,
  }
}

function tube(id: string, position: [number, number, number], direction: [number, number, number, number], length = 35): Tube {
  return {
    id,
    colorId: 2,
    color: 'red',
    position,
    direction,
    length,
    visible: true,
  }
}

function design(): Design {
  const connectedSlide: Slide = {
    id: 'sl_1',
    topTubeId: 't_1',
    handleTubeId: 't_2',
    color: '#e53e3e',
  }
  return {
    tubes: [
      tube('t_1', [0, 0, 0], [4, 0, 0, 0]),
      tube('t_2', [400, 0, 0], [0, 4, 0, 0]),
      tube('t_separate', [1000, 0, 0], [4, 0, 0, 0]),
    ],
    connectors: [
      connector('c_start', [0, 0, 0]),
      connector('c_shared', [400, 0, 0]),
      connector('c_end', [400, 400, 0]),
      connector('c_separate', [1000, 0, 0]),
    ],
    panels: [],
    slides: [connectedSlide],
    corners: [],
    bridges: [],
  }
}

test('moving one tube carries its connected assembly and slide, but not a separate assembly', () => {
  const original = design()
  const result = translateSelection(original, ['t_1'], [100, 0, 0])

  assert.deepEqual(new Set(result.movedIds), new Set(['t_1', 't_2', 'c_start', 'c_shared', 'c_end', 'sl_1']))
  assert.deepEqual(result.design.tubes[0].position, [100, 0, 0])
  assert.deepEqual(result.design.tubes[1].position, [500, 0, 0])
  assert.deepEqual(result.design.connectors[2].position, [500, 400, 0])
  assert.deepEqual(result.design.tubes[2].position, [1000, 0, 0])
  assert.equal(result.design.slides[0].topTubeId, 't_1')
})

test('two disconnected selections move together by the same delta', () => {
  const original = design()
  const result = translateSelection(original, ['t_1', 't_separate'], [0, 200, -50])

  assert.deepEqual(result.design.tubes[0].position, [0, 200, -50])
  assert.deepEqual(result.design.tubes[1].position, [400, 200, -50])
  assert.deepEqual(result.design.tubes[2].position, [1000, 200, -50])
  assert.deepEqual(result.design.connectors[3].position, [1000, 200, -50])
})

test('selecting a derived part expands to its referenced frame', () => {
  const original = design()
  const movedIds = new Set(getMoveClosureIds(original, ['sl_1']))

  assert.equal(movedIds.has('sl_1'), true)
  assert.equal(movedIds.has('t_1'), true)
  assert.equal(movedIds.has('t_2'), true)
  assert.equal(movedIds.has('t_separate'), false)
  assert.deepEqual(getSelectionCenter(original, ['sl_1']), [200, 200, 0])
  const slideCandidate = getSelectionCandidates(original).find(candidate => candidate.id === 'sl_1')
  assert.ok(slideCandidate && slideCandidate.points.length > 0)
})

test('translation rejects non-finite deltas', () => {
  assert.throws(
    () => translateSelection(design(), ['t_1'], [Number.NaN, 0, 0]),
    /three finite numbers/,
  )
})

test('translation snaps to the 10 cm grid unless free movement is requested', () => {
  assert.deepEqual(snapTranslationDelta([149, -151, 50]), [100, -200, 100])
  assert.deepEqual(snapTranslationDelta([149, -151, 50], true), [149, -151, 50])
})
