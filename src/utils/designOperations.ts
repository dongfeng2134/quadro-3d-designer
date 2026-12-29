import type { Connector, Corner, Design, Panel, Slide, Bridge, Tube } from './types'
import { CONNECTOR_SIZE, tubeFarConnector } from './types'

export type Vector3Tuple = [number, number, number]

export interface TranslationResult {
  design: Design
  movedIds: string[]
}

export interface SelectionCandidate {
  id: string
  points: Vector3Tuple[]
}

export const DEFAULT_SNAP_STEP_QDF = 100

const pointKey = (point: Vector3Tuple) => point.map(value => Math.round(value)).join(',')

function addPoint(point: Vector3Tuple, delta: Vector3Tuple): Vector3Tuple {
  return [point[0] + delta[0], point[1] + delta[1], point[2] + delta[2]]
}

function pushToIndex<T>(index: Map<string, T[]>, key: string, value: T) {
  const values = index.get(key)
  if (values) values.push(value)
  else index.set(key, [value])
}

function buildIndex(design: Design) {
  const tubesById = new Map(design.tubes.map(tube => [tube.id, tube]))
  const connectorsById = new Map(design.connectors.map(connector => [connector.id, connector]))
  const panelsById = new Map(design.panels.map(panel => [panel.id, panel]))
  const cornersById = new Map(design.corners.map(corner => [corner.id, corner]))
  const slidesById = new Map(design.slides.map(slide => [slide.id, slide]))
  const bridgesById = new Map(design.bridges.map(bridge => [bridge.id, bridge]))

  const connectorsByPoint = new Map<string, string[]>()
  const tubesByPoint = new Map<string, string[]>()
  const panelsByPoint = new Map<string, string[]>()
  const cornersByPoint = new Map<string, string[]>()
  const slidesByTube = new Map<string, string[]>()
  const bridgesByTube = new Map<string, string[]>()

  for (const connector of design.connectors) {
    pushToIndex(connectorsByPoint, pointKey(connector.position), connector.id)
  }
  for (const tube of design.tubes) {
    pushToIndex(tubesByPoint, pointKey(tube.position), tube.id)
    pushToIndex(tubesByPoint, pointKey(tubeFarConnector(tube)), tube.id)
  }
  for (const panel of design.panels) {
    for (const corner of panel.corners) pushToIndex(panelsByPoint, pointKey(corner), panel.id)
  }
  for (const corner of design.corners) {
    pushToIndex(cornersByPoint, pointKey(corner.jointPos), corner.id)
    pushToIndex(cornersByPoint, pointKey(corner.socketPos), corner.id)
  }
  for (const slide of design.slides) {
    pushToIndex(slidesByTube, slide.topTubeId, slide.id)
    pushToIndex(slidesByTube, slide.handleTubeId, slide.id)
  }
  for (const bridge of design.bridges) {
    pushToIndex(bridgesByTube, bridge.tubeAId, bridge.id)
    pushToIndex(bridgesByTube, bridge.tubeBId, bridge.id)
  }

  return {
    tubesById,
    connectorsById,
    panelsById,
    cornersById,
    slidesById,
    bridgesById,
    connectorsByPoint,
    tubesByPoint,
    panelsByPoint,
    cornersByPoint,
    slidesByTube,
    bridgesByTube,
  }
}

/**
 * Objects that must move together to keep the model connected. Selecting any
 * member of a connected frame selects its whole assembly; disconnected
 * selected assemblies still receive the same translation.
 */
export function getMoveClosureIds(design: Design, selectedIds: Iterable<string>): string[] {
  const index = buildIndex(design)
  const allIds = new Set([
    ...index.tubesById.keys(),
    ...index.connectorsById.keys(),
    ...index.panelsById.keys(),
    ...index.cornersById.keys(),
    ...index.slidesById.keys(),
    ...index.bridgesById.keys(),
  ])
  const moved = new Set<string>()
  const queue: string[] = []

  const enqueue = (id: string | undefined) => {
    if (!id || moved.has(id) || !allIds.has(id)) return
    moved.add(id)
    queue.push(id)
  }
  const enqueueAtPoint = (point: Vector3Tuple) => {
    const key = pointKey(point)
    for (const id of index.connectorsByPoint.get(key) ?? []) enqueue(id)
    for (const id of index.tubesByPoint.get(key) ?? []) enqueue(id)
    for (const id of index.panelsByPoint.get(key) ?? []) enqueue(id)
    for (const id of index.cornersByPoint.get(key) ?? []) enqueue(id)
  }

  for (const id of selectedIds) enqueue(id)

  for (let cursor = 0; cursor < queue.length; cursor++) {
    const id = queue[cursor]

    const tube = index.tubesById.get(id)
    if (tube) {
      enqueueAtPoint(tube.position)
      enqueueAtPoint(tubeFarConnector(tube))
      for (const slideId of index.slidesByTube.get(id) ?? []) enqueue(slideId)
      for (const bridgeId of index.bridgesByTube.get(id) ?? []) enqueue(bridgeId)
      continue
    }

    const connector = index.connectorsById.get(id)
    if (connector) {
      enqueueAtPoint(connector.position)
      continue
    }

    const panel = index.panelsById.get(id)
    if (panel) {
      for (const corner of panel.corners) enqueueAtPoint(corner)
      continue
    }

    const corner = index.cornersById.get(id)
    if (corner) {
      enqueueAtPoint(corner.jointPos)
      enqueueAtPoint(corner.socketPos)
      continue
    }

    const slide = index.slidesById.get(id)
    if (slide) {
      enqueue(slide.topTubeId)
      enqueue(slide.handleTubeId)
      continue
    }

    const bridge = index.bridgesById.get(id)
    if (bridge) {
      enqueue(bridge.tubeAId)
      enqueue(bridge.tubeBId)
    }
  }

  return [...moved]
}

/** Translate every object in the selected assemblies by the same QDF-unit delta. */
export function translateSelection(
  design: Design,
  selectedIds: Iterable<string>,
  delta: Vector3Tuple,
): TranslationResult {
  if (!delta.every(Number.isFinite)) throw new TypeError('Translation delta must contain three finite numbers')

  const movedIds = getMoveClosureIds(design, selectedIds)
  if (movedIds.length === 0 || delta.every(value => value === 0)) return { design, movedIds }

  const moved = new Set(movedIds)
  const translate = (point: Vector3Tuple) => addPoint(point, delta)

  return {
    movedIds,
    design: {
      tubes: design.tubes.map((tube): Tube => moved.has(tube.id)
        ? { ...tube, position: translate(tube.position) }
        : tube),
      connectors: design.connectors.map((connector): Connector => moved.has(connector.id)
        ? { ...connector, position: translate(connector.position) }
        : connector),
      panels: design.panels.map((panel): Panel => moved.has(panel.id)
        ? {
            ...panel,
            corners: panel.corners.map(translate) as Panel['corners'],
          }
        : panel),
      slides: design.slides,
      corners: design.corners.map((corner): Corner => moved.has(corner.id)
        ? {
            ...corner,
            jointPos: translate(corner.jointPos),
            socketPos: translate(corner.socketPos),
          }
        : corner),
      bridges: design.bridges,
    },
  }
}

/** Bounding-box center for the selected assemblies, in QDF units. */
export function getSelectionCenter(design: Design, selectedIds: Iterable<string>): Vector3Tuple | null {
  const moved = new Set(getMoveClosureIds(design, selectedIds))
  const tubes = new Map(design.tubes.map(tube => [tube.id, tube]))
  const points: Vector3Tuple[] = []

  const include = (point: Vector3Tuple) => points.push(point)
  for (const tube of design.tubes) {
    if (!moved.has(tube.id)) continue
    include(tube.position)
    include(tubeFarConnector(tube))
  }
  for (const connector of design.connectors) {
    if (moved.has(connector.id)) include(connector.position)
  }
  for (const panel of design.panels) {
    if (!moved.has(panel.id)) continue
    for (const corner of panel.corners) include(corner)
  }
  for (const corner of design.corners) {
    if (!moved.has(corner.id)) continue
    include(corner.jointPos)
    include(corner.socketPos)
  }
  for (const slide of design.slides as Slide[]) {
    if (!moved.has(slide.id)) continue
    for (const tubeId of [slide.topTubeId, slide.handleTubeId]) {
      const tube = tubes.get(tubeId)
      if (tube) {
        include(tube.position)
        include(tubeFarConnector(tube))
      }
    }
  }
  for (const bridge of design.bridges as Bridge[]) {
    if (!moved.has(bridge.id)) continue
    for (const tubeId of [bridge.tubeAId, bridge.tubeBId]) {
      const tube = tubes.get(tubeId)
      if (tube) {
        include(tube.position)
        include(tubeFarConnector(tube))
      }
    }
  }

  if (points.length === 0) return null
  const min: Vector3Tuple = [...points[0]]
  const max: Vector3Tuple = [...points[0]]
  for (const point of points.slice(1)) {
    for (let axis = 0; axis < 3; axis++) {
      min[axis] = Math.min(min[axis], point[axis])
      max[axis] = Math.max(max[axis], point[axis])
    }
  }
  return [(min[0] + max[0]) / 2, (min[1] + max[1]) / 2, (min[2] + max[2]) / 2]
}

export function hasObject(design: Design, id: string): boolean {
  return design.tubes.some(item => item.id === id)
    || design.connectors.some(item => item.id === id)
    || design.panels.some(item => item.id === id)
    || design.slides.some(item => item.id === id)
    || design.corners.some(item => item.id === id)
    || design.bridges.some(item => item.id === id)
}

function tubeSelectionPoints(tube: Tube): Vector3Tuple[] {
  if (!tube.curved || !tube.curveEnd) {
    const end = tubeFarConnector(tube)
    return [
      tube.position,
      end,
      [
        (tube.position[0] + end[0]) / 2,
        (tube.position[1] + end[1]) / 2,
        (tube.position[2] + end[2]) / 2,
      ],
    ]
  }

  const magnitude = Math.hypot(tube.direction[0], tube.direction[1], tube.direction[2]) || 1
  const startDir: Vector3Tuple = [
    tube.direction[0] / magnitude,
    tube.direction[1] / magnitude,
    tube.direction[2] / magnitude,
  ]
  const endDir = tube.curveEnd
  const radius = (tube.length + CONNECTOR_SIZE) * 10
  const center: Vector3Tuple = [
    tube.position[0] + radius * endDir[0],
    tube.position[1] + radius * endDir[1],
    tube.position[2] + radius * endDir[2],
  ]
  return [0, 0.25, 0.5, 0.75, 1].map(progress => {
    const angle = progress * Math.PI / 2
    return [
      center[0] + radius * (-endDir[0] * Math.cos(angle) + startDir[0] * Math.sin(angle)),
      center[1] + radius * (-endDir[1] * Math.cos(angle) + startDir[1] * Math.sin(angle)),
      center[2] + radius * (-endDir[2] * Math.cos(angle) + startDir[2] * Math.sin(angle)),
    ]
  })
}

/** Representative 3D points used to project every selectable object for marquee selection. */
export function getSelectionCandidates(design: Design): SelectionCandidate[] {
  const tubes = new Map(design.tubes.map(tube => [tube.id, tube]))
  const tubePoints = (tubeId: string) => {
    const tube = tubes.get(tubeId)
    return tube ? tubeSelectionPoints(tube) : []
  }

  return [
    ...design.tubes.map(tube => ({ id: tube.id, points: tubeSelectionPoints(tube) })),
    ...design.connectors.map(connector => ({ id: connector.id, points: [connector.position] })),
    ...design.panels.map(panel => ({ id: panel.id, points: [...panel.corners] })),
    ...design.slides.map(slide => ({
      id: slide.id,
      points: [...tubePoints(slide.topTubeId), ...tubePoints(slide.handleTubeId)],
    })),
    ...design.corners.map(corner => ({
      id: corner.id,
      points: [corner.jointPos, corner.socketPos],
    })),
    ...design.bridges.map(bridge => ({
      id: bridge.id,
      points: [...tubePoints(bridge.tubeAId), ...tubePoints(bridge.tubeBId)],
    })),
  ]
}

/** Snap a QDF-unit translation delta. One default step is 10 cm (100 QDF units). */
export function snapTranslationDelta(
  delta: Vector3Tuple,
  free = false,
  step = DEFAULT_SNAP_STEP_QDF,
): Vector3Tuple {
  if (!Number.isFinite(step) || step <= 0) throw new RangeError('Snap step must be a positive finite number')
  return delta.map(value => (
    free
      ? Math.round(value)
      : Math.round(value / step) * step
  )) as Vector3Tuple
}
