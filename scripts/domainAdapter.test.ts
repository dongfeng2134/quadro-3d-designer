import assert from 'node:assert/strict'
import test from 'node:test'
import type { Connector, Design, Tube } from '../src/utils/types.ts'
import {
  initialState,
  reduceDesignStateJson,
  type JsonObject,
} from '../migration/domainAdapter.ts'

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

function tube(
  id: string,
  position: [number, number, number],
  direction: [number, number, number, number],
  length = 35,
): Tube {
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

function withDesign(design: Design): JsonObject {
  return {
    ...initialState(),
    design,
  }
}

function rectangleDesign(): Design {
  const corners = [
    [0, 0, 0],
    [400, 0, 0],
    [400, 400, 0],
    [0, 400, 0],
  ] as const
  return {
    tubes: [
      tube('t_bottom', [...corners[0]], [4, 0, 0, 0]),
      tube('t_left', [...corners[0]], [0, 4, 0, 0]),
      tube('t_top', [...corners[3]], [4, 0, 0, 0]),
      tube('t_right', [...corners[1]], [0, 4, 0, 0]),
    ],
    connectors: corners.map((position, index) =>
      connector(`c_${index}`, [...position])
    ),
    panels: [],
    slides: [],
    corners: [],
    bridges: [],
  }
}

function reduce(state: JsonObject, action: JsonObject, seed = 100): JsonObject {
  return reduceDesignStateJson(state, action, seed)
}

test('set color then add a tube creates deterministic connector and one undo step', () => {
  const selected = reduce(initialState(), { type: 'SET_COLOR', color: 'red' }, 10)
  const added = reduce(
    selected,
    {
      type: 'ADD_TUBE',
      connectorId: 'c_origin',
      direction: [1, 0, 0],
    },
    100,
  )
  const design = added.design as Design

  assert.equal(design.tubes[0].id, 't_100')
  assert.deepEqual(design.tubes[0].direction, [4, 0, 0, 0])
  assert.equal(design.tubes[0].length, 35)
  assert.equal(design.connectors[1].id, 'c_101')
  assert.equal(design.connectors[1].position[0], 400)
  assert.equal((added.past as unknown[]).length, 1)

  const undone = reduce(added, { type: 'UNDO' })
  assert.equal((undone.design as Design).tubes.length, 0)
  assert.equal((undone.future as unknown[]).length, 1)

  const redone = reduce(undone, { type: 'REDO' })
  assert.equal((redone.design as Design).tubes[0].id, 't_100')
})

test('single and additive selection preserve baseline id semantics', () => {
  const one = reduce(initialState(), { type: 'SELECT', id: 't_1' })
  assert.deepEqual(one.selectedIds, ['t_1'])
  assert.equal(one.selectedId, 't_1')

  const two = reduce(one, { type: 'SELECT', id: 't_2', additive: true })
  assert.deepEqual(two.selectedIds, ['t_1', 't_2'])
  assert.equal(two.selectedId, null)

  const toggled = reduce(two, { type: 'SELECT', id: 't_1', additive: true })
  assert.deepEqual(toggled.selectedIds, ['t_2'])

  const many = reduce(
    toggled,
    { type: 'SELECT_MANY', ids: ['t_2', 't_3', 't_3'], additive: true },
  )
  assert.deepEqual(many.selectedIds, ['t_2', 't_3'])
})

test('panel deletion protection keeps selected boundary tubes', () => {
  const design: Design = {
    tubes: [tube('t_bottom', [0, 0, 0], [4, 0, 0, 0])],
    connectors: [
      connector('c_start', [0, 0, 0]),
      connector('c_end', [400, 0, 0]),
    ],
    panels: [{
      id: 'p_1',
      corners: [[0, 0, 0], [400, 0, 0], [400, 400, 0], [0, 400, 0]],
      color: '#e53e3e',
    }],
    slides: [],
    corners: [],
    bridges: [],
  }
  const state = {
    ...withDesign(design),
    selectedIds: ['t_bottom'],
    selectedId: 't_bottom',
  }
  const next = reduce(state, { type: 'DELETE_SELECTED' })

  assert.equal((next.design as Design).tubes.length, 1)
  assert.equal(next.toast, 'toast.panelBoundary')
  assert.deepEqual(next.selectedIds, [])
})

test('corner creation and flip update connected geometry and history', () => {
  const cornered = reduce(
    initialState(),
    { type: 'ADD_CORNER', connectorId: 'c_origin', direction: [1, 0, 0] },
    200,
  )
  const corner = (cornered.design as Design).corners[0]
  assert.equal(corner.id, 'k_200')
  assert.equal(corner.dir[0], 1)

  const socket = corner.socketPos
  const attached = reduce(
    cornered,
    {
      type: 'ADD_TUBE',
      connectorId: 'c_201',
      direction: [1, 0, 0],
    },
    300,
  )
  assert.equal((attached.design as Design).tubes[0].id, 't_300')

  const attachedDesign = attached.design as Design
  const withMidConnector = {
    ...attached,
    design: {
      ...attachedDesign,
      connectors: [
        ...attachedDesign.connectors,
        connector('c_mid', [400, 0, 0]),
      ],
    },
  }
  const flipped = reduce(
    withMidConnector,
    { type: 'FLIP_CORNER', cornerId: 'k_200' },
    400,
  )
  const nextCorner = (flipped.design as Design).corners[0]
  const nextTube = (flipped.design as Design).tubes[0]
  assert.equal(nextCorner.flip, true)
  assert.equal(nextTube.position[0], 0)
  assert.notDeepEqual(nextCorner.jointPos, socket)
})

test('editing panel material and orientation follows the current reducer', () => {
  const design: Design = {
    tubes: [],
    connectors: [],
    panels: [{
      id: 'p_1',
      corners: [[0, 0, 0], [400, 0, 0], [400, 400, 0], [0, 400, 0]],
      color: '#e53e3e',
    }],
    slides: [],
    corners: [],
    bridges: [],
  }
  const material = reduce(
    withDesign(design),
    { type: 'SET_PANEL_MATERIAL', panelId: 'p_1', material: 'glass' },
  )
  const flipped = reduce(material, { type: 'FLIP_PANEL', panelId: 'p_1' })
  const panel = (flipped.design as Design).panels[0]

  assert.equal(panel.material, 'glass')
  assert.equal(panel.normalFlip, true)
})

test('panel, slide, and bridge creation preserve their derived relationships', () => {
  const red = reduce(
    withDesign(rectangleDesign()),
    { type: 'SET_COLOR', color: 'red' },
  )

  const panelFirst = reduce(
    red,
    { type: 'ADD_PANEL', tubeId: 't_bottom' },
    500,
  )
  const withPanel = reduce(panelFirst, { type: 'ADD_PANEL', tubeId: 't_left' }, 500)
  const panel = (withPanel.design as Design).panels[0]
  assert.equal(panel.id, 'p_500')
  assert.deepEqual(panel.corners, [
    [0, 0, 0],
    [400, 0, 0],
    [400, 400, 0],
    [0, 400, 0],
  ])

  const slideFirst = reduce(
    withPanel,
    { type: 'ADD_SLIDE', tubeId: 't_bottom' },
    510,
  )
  const withSlide = reduce(slideFirst, { type: 'ADD_SLIDE', tubeId: 't_right' }, 510)
  const slide = (withSlide.design as Design).slides[0]
  assert.equal(slide.id, 'sl_510')
  assert.equal(slide.topTubeId, 't_bottom')
  assert.equal(slide.handleTubeId, 't_right')
  assert.equal(slide.color, '#e53e3e')

  const bridgeFirst = reduce(
    withSlide,
    { type: 'ADD_BRIDGE', tubeId: 't_bottom' },
    520,
  )
  const withBridge = reduce(bridgeFirst, { type: 'ADD_BRIDGE', tubeId: 't_top' }, 520)
  const bridge = (withBridge.design as Design).bridges[0]
  assert.equal(bridge.id, 'br_520')
  assert.equal(bridge.tubeAId, 't_bottom')
  assert.equal(bridge.tubeBId, 't_top')
  assert.equal(bridge.color, '#e53e3e')
})

test('color, curve rotation, preview restore, and clear follow baseline behavior', () => {
  const design: Design = {
    tubes: [{
      ...tube('t_curved', [0, 0, 0], [4, 0, 0, 0]),
      curved: true,
      curveEnd: [0, 1, 0],
    }],
    connectors: [
      connector('c_start', [0, 0, 0]),
      connector('c_turn', [400, 400, 0]),
    ],
    panels: [],
    slides: [{
      id: 'sl_1',
      topTubeId: 't_curved',
      handleTubeId: 't_curved',
      color: '#e53e3e',
    }],
    corners: [],
    bridges: [{
      id: 'br_1',
      tubeAId: 't_curved',
      tubeBId: 't_curved',
      color: '#e53e3e',
    }],
  }
  const base = {
    ...withDesign(design),
    selectedColor: 'blue',
    selectedLength: 25,
    selectedIds: ['t_curved'],
    selectedId: 't_curved',
  }
  const colored = reduce(
    base,
    { type: 'EDIT_TUBE_COLOR', tubeId: 't_curved', color: 'green' },
  )
  assert.equal((colored.design as Design).tubes[0].color, 'green')
  assert.equal((colored.design as Design).tubes[0].colorId, 3)

  const rotated = reduce(
    colored,
    { type: 'ROTATE_CURVE', tubeId: 't_curved', direction: 1 },
  )
  assert.deepEqual((rotated.design as Design).tubes[0].curveEnd, [0, 0, 1])

  const preview = reduce(
    rotated,
    {
      type: 'LOAD_PREVIEW',
      design: {
        ...design,
        tubes: [tube('t_other', [0, 0, 0], [4, 0, 0, 0])],
      },
    },
  )
  assert.deepEqual(preview.selectedIds, [])
  assert.deepEqual(preview.past, [])
  assert.deepEqual(preview.future, [])
  assert.equal((preview.design as Design).tubes[0].id, 't_other')

  const cleared = reduce(preview, { type: 'CLEAR' })
  assert.deepEqual(
    cleared.design,
    initialState().design,
  )
  assert.equal((cleared.past as unknown[]).length, 1)
  assert.equal(
    ((cleared.past as JsonObject[])[0].tubes as Tube[])[0].id,
    't_other',
  )
})

test('direct property edits and explicit design commits follow baseline behavior', () => {
  const design: Design = {
    tubes: [tube('t_1', [0, 0, 0], [4, 0, 0, 0])],
    connectors: [
      connector('c_start', [0, 0, 0]),
      connector('c_end', [400, 0, 0]),
    ],
    panels: [{
      id: 'p_1',
      corners: [[0, 0, 0], [400, 0, 0], [400, 400, 0], [0, 400, 0]],
      color: '#e53e3e',
    }],
    slides: [{
      id: 'sl_1',
      topTubeId: 't_1',
      handleTubeId: 't_1',
      color: '#e53e3e',
    }],
    corners: [],
    bridges: [{
      id: 'br_1',
      tubeAId: 't_1',
      tubeBId: 't_1',
      color: '#e53e3e',
    }],
  }
  let state = reduce(initialState(), { type: 'SET_DESIGN', design }, 600)
  assert.deepEqual((state.design as Design).tubes[0].position, [0, 0, 0])
  assert.deepEqual(state.past, [])

  state = reduce(state, { type: 'SET_HIGHLIGHT', ids: ['t_1', 'c_end'] })
  assert.deepEqual(state.highlightedIds, ['t_1', 'c_end'])
  state = reduce(
    state,
    { type: 'EDIT_PANEL_COLOR', panelId: 'p_1', color: '#3182ce' },
  )
  state = reduce(state, { type: 'TOGGLE_RAINBOW_DIR', panelId: 'p_1' })
  state = reduce(
    state,
    { type: 'EDIT_SLIDE_COLOR', slideId: 'sl_1', color: '#3182ce' },
  )
  state = reduce(state, { type: 'FLIP_SLIDE', slideId: 'sl_1' })
  state = reduce(
    state,
    { type: 'EDIT_BRIDGE_COLOR', bridgeId: 'br_1', color: '#3182ce' },
  )
  state = reduce(state, { type: 'DELETE_PANEL', panelId: 'p_1' })

  const edited = state.design as Design
  assert.equal(edited.panels.length, 0)
  assert.equal(edited.slides[0].color, '#3182ce')
  assert.equal(edited.slides[0].flip, true)
  assert.equal(edited.bridges[0].color, '#3182ce')

  const committed = reduce(
    state,
    {
      type: 'COMMIT_DESIGN',
      design: {
        ...edited,
        panels: [{
          id: 'p_2',
          corners: [[0, 0, 0], [100, 0, 0], [100, 100, 0], [0, 100, 0]],
          color: '#38a169',
        }],
      },
    },
  )
  assert.equal((committed.design as Design).panels[0].id, 'p_2')
  assert.equal((committed.past as unknown[]).length, 7)
})
