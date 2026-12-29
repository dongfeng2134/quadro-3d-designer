import { createContext, useContext, useReducer, useEffect, useCallback, type Dispatch, type ReactNode } from 'react'
import type { Design, Tube, Connector, Panel, Slide, Corner, Bridge, TubeColor, TubeLength, SelectedColor } from '../utils/types'
import { COLOR_HEX, CONNECTOR_SIZE, DIAGONAL_STUB_FACTOR, computeTubeEndpoint, computeCurvedEndpoint, tubeFarConnector } from '../utils/types'

const COLORS: TubeColor[] = ['red', 'green', 'blue', 'yellow']

function leastUsedColor(tubes: Tube[], connPos: [number, number, number]): TubeColor {
  const pk = (p: [number, number, number]) => p.map(v => Math.round(v)).join(',')
  const key = pk(connPos)
  const counts: Record<TubeColor, number> = { red: 0, green: 0, blue: 0, yellow: 0 }
  for (const t of tubes) {
    const end = tubeFarConnector(t)
    if (pk(t.position) === key || pk(end) === key) counts[t.color]++
  }
  const min = Math.min(...COLORS.map(c => counts[c]))
  const candidates = COLORS.filter(c => counts[c] === min)
  return candidates[Math.floor(Math.random() * candidates.length)]
}

function tubeEndpoints(t: Tube): [[number, number, number], [number, number, number]] {
  return [t.position, tubeFarConnector(t)]
}

const pk = (p: [number, number, number]) => p.map(v => Math.round(v)).join(',')

/** True if both endpoints of a tube lie on the perimeter of any of the panels. */
function tubeOnPanelBoundary(tube: Tube, panels: Panel[]): boolean {
  const [t1, t2] = tubeEndpoints(tube)
  const onEdge = (p: [number, number, number], corners: Panel['corners']) => {
    const pr = p.map(v => Math.round(v))
    for (let i = 0; i < 4; i++) {
      const a = corners[i].map(v => Math.round(v))
      const b = corners[(i + 1) % 4].map(v => Math.round(v))
      const ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]]
      const ap = [pr[0] - a[0], pr[1] - a[1], pr[2] - a[2]]
      const abLen = Math.sqrt(ab[0] ** 2 + ab[1] ** 2 + ab[2] ** 2)
      if (abLen === 0) continue
      const t = (ap[0] * ab[0] + ap[1] * ab[1] + ap[2] * ab[2]) / (abLen * abLen)
      if (t < -0.01 || t > 1.01) continue
      const proj = [a[0] + ab[0] * t, a[1] + ab[1] * t, a[2] + ab[2] * t]
      const dist = Math.sqrt((pr[0] - proj[0]) ** 2 + (pr[1] - proj[1]) ** 2 + (pr[2] - proj[2]) ** 2)
      if (dist < 1) return true
    }
    return false
  }
  return panels.some(panel => onEdge(t1, panel.corners) && onEdge(t2, panel.corners))
}

let _seq = 0
function newConnId() { return `c_${Date.now()}_${_seq++}` }

/** Rebuild the connector list so there is exactly one connector at every tube
 *  endpoint and corner joint/socket, preserving existing ids by position. */
function reconcileConnectors(existing: Connector[], tubes: Tube[], corners: Corner[]): Connector[] {
  const byPos = new Map<string, Connector>()
  for (const c of existing) if (!byPos.has(pk(c.position))) byPos.set(pk(c.position), c)
  const needed = new Set<string>()
  const ensure = (p: [number, number, number]) => {
    const k = pk(p)
    needed.add(k)
    if (!byPos.has(k)) {
      byPos.set(k, { id: newConnId(), type: 1, position: [...p], direction: [4, 0, 0, 0], visible: true, bitmask: 4095, id1: 0, id2: 0 })
    }
  }
  for (const t of tubes) { ensure(t.position); ensure(tubeFarConnector(t)) }
  for (const c of corners) { ensure(c.jointPos); ensure(c.socketPos) }
  const result = [...needed].map(k => byPos.get(k)!)
  if (result.length === 0) {
    return [{ id: 'c_origin', type: 1, position: [0, 0, 0], direction: [4, 0, 0, 0], visible: true, bitmask: 4095, id1: 0, id2: 0 }]
  }
  return result
}

function findPanelCorners(
  tubeA: Tube, tubeB: Tube, tubes: Tube[]
): [[number, number, number], [number, number, number], [number, number, number], [number, number, number]] | null {
  const [a1, a2] = tubeEndpoints(tubeA)
  const [b1, b2] = tubeEndpoints(tubeB)

  // find shared connector between the two tubes
  let shared: [number, number, number] | null = null
  let aOther: [number, number, number] | null = null
  let bOther: [number, number, number] | null = null

  if (pk(a1) === pk(b1)) { shared = a1; aOther = a2; bOther = b2 }
  else if (pk(a1) === pk(b2)) { shared = a1; aOther = a2; bOther = b1 }
  else if (pk(a2) === pk(b1)) { shared = a2; aOther = a1; bOther = b2 }
  else if (pk(a2) === pk(b2)) { shared = a2; aOther = a1; bOther = b1 }

  if (!shared || !aOther || !bOther) return null

  // dirA = direction along tubeA, dirB = direction along tubeB (in QDF units)
  const dirA: [number, number, number] = [aOther[0] - shared[0], aOther[1] - shared[1], aOther[2] - shared[2]]
  const dirB: [number, number, number] = [bOther[0] - shared[0], bOther[1] - shared[1], bOther[2] - shared[2]]

  // build a set of all tube segments as "startKey->endKey"
  // True if a straight chain of tubes covers from→to (an edge may be split into
  // several shorter tubes, e.g. a 15cm + a 25cm tube instead of one 35cm tube).
  const edgeCovered = (from: [number, number, number], to: [number, number, number]): boolean => {
    const fx = to[0] - from[0], fy = to[1] - from[1], fz = to[2] - from[2]
    const flen = Math.hypot(fx, fy, fz)
    if (flen === 0) return true
    const fdir = [fx / flen, fy / flen, fz / flen]
    let cur = from
    let guard = 0
    while (pk(cur) !== pk(to)) {
      if (guard++ > 50) return false
      const remaining = Math.hypot(to[0] - cur[0], to[1] - cur[1], to[2] - cur[2])
      let advanced = false
      for (const t of tubes) {
        const [e1, e2] = tubeEndpoints(t)
        let next: [number, number, number] | null = null
        if (pk(e1) === pk(cur)) next = e2
        else if (pk(e2) === pk(cur)) next = e1
        if (!next) continue
        const nx = next[0] - cur[0], ny = next[1] - cur[1], nz = next[2] - cur[2]
        const nlen = Math.hypot(nx, ny, nz)
        if (nlen === 0) continue
        const dot = (nx / nlen) * fdir[0] + (ny / nlen) * fdir[1] + (nz / nlen) * fdir[2]
        if (dot > 0.999 && nlen <= remaining + 1) { cur = next; advanced = true; break }
      }
      if (!advanced) return false
    }
    return true
  }

  const norm = (v: [number, number, number]): [number, number, number] => {
    const l = Math.hypot(v[0], v[1], v[2]) || 1
    return [v[0] / l, v[1] / l, v[2] / l]
  }
  const uHat = norm(dirA)
  const vHat = norm(dirB)

  // connectors reachable from `from` along a straight line in `dir`, via a chain
  // of colinear tubes (handles edges built from mixed-length tubes)
  const reach = (from: [number, number, number], dir: [number, number, number]) => {
    const pts: [number, number, number][] = [from]
    let cur = from
    let guard = 0
    while (guard++ < 50) {
      let next: [number, number, number] | null = null
      for (const t of tubes) {
        const [e1, e2] = tubeEndpoints(t)
        let cand: [number, number, number] | null = null
        if (pk(e1) === pk(cur)) cand = e2
        else if (pk(e2) === pk(cur)) cand = e1
        if (!cand) continue
        const d = norm([cand[0] - cur[0], cand[1] - cur[1], cand[2] - cur[2]])
        if (d[0] * dir[0] + d[1] * dir[1] + d[2] * dir[2] > 0.999) { next = cand; break }
      }
      if (!next) break
      pts.push(next)
      cur = next
    }
    return pts
  }

  const aLine = reach(shared, uHat) // [shared, A1, A2, ...] along tubeA
  const bLine = reach(shared, vHat) // [shared, B1, B2, ...] along tubeB

  // plane normal, to ignore tubes leaving the panel plane
  const nHat = norm([
    dirA[1] * dirB[2] - dirA[2] * dirB[1],
    dirA[2] * dirB[0] - dirA[0] * dirB[2],
    dirA[0] * dirB[1] - dirA[1] * dirB[0],
  ])

  // is any tube's midpoint strictly inside the rectangle [shared, cornerA, far, cornerB]?
  const hasInteriorTube = (cornerA: [number, number, number], cornerB: [number, number, number]) => {
    const uLen = Math.hypot(cornerA[0] - shared[0], cornerA[1] - shared[1], cornerA[2] - shared[2]) || 1
    const vLen = Math.hypot(cornerB[0] - shared[0], cornerB[1] - shared[1], cornerB[2] - shared[2]) || 1
    const eps = 0.02
    for (const t of tubes) {
      const [e1, e2] = tubeEndpoints(t)
      const mid: [number, number, number] = [(e1[0] + e2[0]) / 2, (e1[1] + e2[1]) / 2, (e1[2] + e2[2]) / 2]
      const rel: [number, number, number] = [mid[0] - shared[0], mid[1] - shared[1], mid[2] - shared[2]]
      const off = rel[0] * nHat[0] + rel[1] * nHat[1] + rel[2] * nHat[2]
      if (Math.abs(off) > 1) continue // out of plane
      const s = (rel[0] * uHat[0] + rel[1] * uHat[1] + rel[2] * uHat[2]) / uLen
      const tt = (rel[0] * vHat[0] + rel[1] * vHat[1] + rel[2] * vHat[2]) / vLen
      if (s > eps && s < 1 - eps && tt > eps && tt < 1 - eps) return true
    }
    return false
  }

  // largest rectangle first: farthest reachable corner on each axis, shrink if needed
  for (let ai = aLine.length - 1; ai >= 1; ai--) {
    for (let bj = bLine.length - 1; bj >= 1; bj--) {
      const cornerA = aLine[ai]
      const cornerB = bLine[bj]
      const far: [number, number, number] = [
        cornerA[0] + cornerB[0] - shared[0],
        cornerA[1] + cornerB[1] - shared[1],
        cornerA[2] + cornerB[2] - shared[2],
      ]
      // bottom (shared→cornerA) and left (shared→cornerB) are covered by construction;
      // verify the far two edges close the loop
      if (!edgeCovered(cornerB, far)) continue   // top edge (parallel to bottom)
      if (!edgeCovered(cornerA, far)) continue   // right edge (parallel to left)
      if (hasInteriorTube(cornerA, cornerB)) continue
      return [shared, cornerA, far, cornerB]
    }
  }

  return null
}

export interface DesignState {
  design: Design
  past: Design[]
  future: Design[]
  selectedColor: SelectedColor
  selectedLength: TubeLength
  selectedId: string | null
  selectedIds: string[]
  highlightedIds: string[]
  panelFirstTube: string | null
  slideFirstTube: string | null
  bridgeFirstTube: string | null
  diagonal: boolean
  curved: boolean
  toast: string | null
}

export type DesignAction =
  | { type: 'SET_DESIGN'; design: Design }
  | { type: 'LOAD_PREVIEW'; design: Design }
  | { type: 'SET_COLOR'; color: SelectedColor }
  | { type: 'SET_LENGTH'; length: TubeLength }
  | { type: 'TOGGLE_DIAGONAL' }
  | { type: 'TOGGLE_CURVED' }
  | { type: 'DISMISS_TOAST' }
  | { type: 'SET_TOAST'; message: string }
  | { type: 'SELECT'; id: string | null; additive?: boolean }
  | { type: 'SELECT_MANY'; ids: string[]; additive?: boolean }
  | { type: 'COMMIT_DESIGN'; design: Design }
  | { type: 'UNDO' }
  | { type: 'REDO' }
  | { type: 'SET_HIGHLIGHT'; ids: string[] }
  | { type: 'DELETE_SELECTED' }
  | { type: 'ADD_TUBE'; connectorId: string; direction: [number, number, number]; curveEnd?: [number, number, number] }
  | { type: 'ADD_CORNER'; connectorId: string; direction: [number, number, number] }
  | { type: 'FLIP_CORNER'; cornerId: string }
  | { type: 'ADD_PANEL'; tubeId: string }
  | { type: 'DELETE_PANEL'; panelId: string }
  | { type: 'EDIT_TUBE_COLOR'; tubeId: string; color: TubeColor }
  | { type: 'EDIT_PANEL_COLOR'; panelId: string; color: string }
  | { type: 'FLIP_PANEL'; panelId: string }
  | { type: 'SET_PANEL_MATERIAL'; panelId: string; material: import('../utils/types').PanelMaterial }
  | { type: 'TOGGLE_RAINBOW_DIR'; panelId: string }
  | { type: 'ADD_SLIDE'; tubeId: string }
  | { type: 'FLIP_SLIDE'; slideId: string }
  | { type: 'ROTATE_CURVE'; tubeId: string; direction: 1 | -1 }
  | { type: 'EDIT_SLIDE_COLOR'; slideId: string; color: string }
  | { type: 'ADD_BRIDGE'; tubeId: string }
  | { type: 'EDIT_BRIDGE_COLOR'; bridgeId: string; color: string }
  | { type: 'CLEAR' }

type State = DesignState
type Action = DesignAction

const colorToId: Record<TubeColor, number> = { red: 2, green: 3, blue: 4, yellow: 5 }

let idSeq = Date.now()
const uid = (p: string) => `${p}_${idSeq++}`

function completeDesign(value: Design): Design {
  // Tolerate partial imports by defaulting arrays added in newer versions.
  const design = value as Partial<Design>
  return {
    tubes: design.tubes ?? [],
    connectors: design.connectors ?? [],
    panels: design.panels ?? [],
    slides: design.slides ?? [],
    corners: design.corners ?? [],
    bridges: design.bridges ?? [],
  }
}

function restoreDesign(state: State, design: Design): State {
  const validIds = new Set([
    ...design.tubes.map(item => item.id),
    ...design.connectors.map(item => item.id),
    ...design.panels.map(item => item.id),
    ...design.slides.map(item => item.id),
    ...design.corners.map(item => item.id),
    ...design.bridges.map(item => item.id),
  ])
  const tubeIds = new Set(design.tubes.map(item => item.id))
  const selectedIds = state.selectedIds.filter(id => validIds.has(id))
  const selectedId = state.selectedId && validIds.has(state.selectedId)
    ? state.selectedId
    : selectedIds.length === 1 ? selectedIds[0] : null
  return {
    ...state,
    design,
    selectedId,
    selectedIds,
    highlightedIds: state.highlightedIds.filter(id => validIds.has(id)),
    panelFirstTube: state.panelFirstTube && tubeIds.has(state.panelFirstTube) ? state.panelFirstTube : null,
    slideFirstTube: state.slideFirstTube && tubeIds.has(state.slideFirstTube) ? state.slideFirstTube : null,
    bridgeFirstTube: state.bridgeFirstTube && tubeIds.has(state.bridgeFirstTube) ? state.bridgeFirstTube : null,
  }
}

function reduceState(state: State, action: Action): State {
  switch (action.type) {
    case 'SET_DESIGN': {
      return {
        ...state,
        design: completeDesign(action.design),
        selectedId: null, selectedIds: [], highlightedIds: [], panelFirstTube: null, slideFirstTube: null,
      }
    }
    case 'LOAD_PREVIEW': {
      return restoreDesign(state, completeDesign(action.design))
    }
    case 'SET_COLOR':
      return { ...state, selectedColor: action.color }
    case 'SET_LENGTH':
      return { ...state, selectedLength: action.length }
    case 'TOGGLE_DIAGONAL':
      return { ...state, diagonal: !state.diagonal }
    case 'TOGGLE_CURVED':
      return { ...state, curved: !state.curved }
    case 'DISMISS_TOAST':
      return { ...state, toast: null }
    case 'SET_TOAST':
      return { ...state, toast: action.message }
    case 'SELECT': {
      const base = { ...state, panelFirstTube: null, slideFirstTube: null, bridgeFirstTube: null, diagonal: false, highlightedIds: [] }
      if (!action.id) return { ...base, selectedId: null, selectedIds: [] }
      let ids: string[]
      if (action.additive) {
        ids = state.selectedIds.includes(action.id)
          ? state.selectedIds.filter(x => x !== action.id)
          : [...state.selectedIds, action.id]
      } else {
        ids = [action.id]
      }
      // selectedId drives the single-item edit panels — null when 0 or >1 selected
      return { ...base, selectedIds: ids, selectedId: ids.length === 1 ? ids[0] : null }
    }
    case 'SELECT_MANY': {
      const base = { ...state, panelFirstTube: null, slideFirstTube: null, bridgeFirstTube: null, diagonal: false, highlightedIds: [] }
      const ids = action.additive
        ? [...new Set([...state.selectedIds, ...action.ids])]
        : [...new Set(action.ids)]
      return { ...base, selectedIds: ids, selectedId: ids.length === 1 ? ids[0] : null }
    }
    case 'COMMIT_DESIGN':
      return { ...state, design: action.design }
    case 'SET_HIGHLIGHT': {
      // toggle off when the same set is clicked again
      const cur = [...state.highlightedIds].sort().join(',')
      const next = [...action.ids].sort().join(',')
      return { ...state, highlightedIds: cur === next && cur !== '' ? [] : action.ids }
    }
    case 'DELETE_SELECTED': {
      const ids = new Set(state.selectedIds.length ? state.selectedIds : (state.selectedId ? [state.selectedId] : []))
      if (ids.size === 0) return state

      // remove selected panels, slides, corners outright
      const panels = state.design.panels.filter(p => !ids.has(p.id))
      let corners = state.design.corners.filter(cn => !ids.has(cn.id))
      let slides = state.design.slides.filter(s => !ids.has(s.id))
      let bridges = state.design.bridges.filter(b => !ids.has(b.id))

      // tubes: remove selected, but keep any that are boundaries of a *surviving* panel
      let blocked = false
      const tubes = state.design.tubes.filter(t => {
        if (!ids.has(t.id)) return true
        if (tubeOnPanelBoundary(t, panels)) { blocked = true; return true }
        return false
      })

      // drop slides whose tubes are gone
      slides = slides.filter(s =>
        tubes.some(t => t.id === s.topTubeId) && tubes.some(t => t.id === s.handleTubeId)
      )
      // drop bridges whose tubes are gone
      bridges = bridges.filter(b =>
        tubes.some(t => t.id === b.tubeAId) && tubes.some(t => t.id === b.tubeBId)
      )

      // connectors kept if referenced by a remaining tube or corner; drop orphan corners
      const tubePositions = new Set<string>()
      for (const t of tubes) { tubePositions.add(pk(t.position)); tubePositions.add(pk(tubeFarConnector(t))) }
      corners = corners.filter(cn => tubePositions.has(pk(cn.jointPos)))
      const keep = new Set(tubePositions)
      for (const cn of corners) { keep.add(pk(cn.jointPos)); keep.add(pk(cn.socketPos)) }
      let connectors = state.design.connectors.filter(c => keep.has(pk(c.position)))
      if (tubes.length === 0 && connectors.length === 0) {
        connectors = [{ id: 'c_origin', type: 1, position: [0, 0, 0], direction: [4, 0, 0, 0], visible: true, bitmask: 4095, id1: 0, id2: 0 }]
      }

      return {
        ...state,
        design: { tubes, connectors, panels, slides, corners, bridges },
        selectedId: null,
        selectedIds: [],
        toast: blocked ? 'toast.panelBoundary' : state.toast,
      }
    }
    case 'ADD_TUBE': {
      const conn = state.design.connectors.find(c => c.id === action.connectorId)
      if (!conn) return state
      const dir: [number, number, number, number] = [action.direction[0] * 4, action.direction[1] * 4, action.direction[2] * 4, 0]
      const lengthCm = state.selectedLength
      const color: TubeColor = state.selectedColor === 'random' ? leastUsedColor(state.design.tubes, conn.position) : state.selectedColor
      const isCurved = !!action.curveEnd
      const newTube: Tube = {
        id: uid('t'),
        colorId: colorToId[color],
        color,
        position: [...conn.position],
        direction: dir,
        length: lengthCm,
        visible: true,
        ...(isCurved ? { curved: true, curveEnd: action.curveEnd } : {}),
      }
      const endpoint = isCurved
        ? computeCurvedEndpoint(conn.position, dir, action.curveEnd!, lengthCm)
        : computeTubeEndpoint(conn.position, dir, lengthCm + CONNECTOR_SIZE)
      const pk = (p: [number, number, number]) => p.map(v => Math.round(v)).join(',')
      const existing = state.design.connectors.find(c => pk(c.position) === pk(endpoint))
      const newConnectors = existing
        ? state.design.connectors
        : [...state.design.connectors, {
            id: uid('c'),
            type: 1,
            position: endpoint,
            direction: [4, 0, 0, 0] as [number, number, number, number],
            visible: true,
            bitmask: 4095,
            id1: 0,
            id2: 0,
          }]
      return {
        ...state,
        design: {
          ...state.design,
          tubes: [...state.design.tubes, newTube],
          connectors: newConnectors,
        },
      }
    }
    case 'ADD_CORNER': {
      const conn = state.design.connectors.find(c => c.id === action.connectorId)
      if (!conn) return state
      const pk = (p: [number, number, number]) => p.map(v => Math.round(v)).join(',')
      // already bent? only one corner per connector
      if (state.design.corners.some(cn => pk(cn.jointPos) === pk(conn.position))) return state
      const d = action.direction
      const mag = Math.sqrt(d[0] ** 2 + d[1] ** 2 + d[2] ** 2) || 1
      const dir: [number, number, number] = [d[0] / mag, d[1] / mag, d[2] / mag]
      // stub length: (√2−1)/2 · span of the currently selected tube
      const s = DIAGONAL_STUB_FACTOR * (state.selectedLength + CONNECTOR_SIZE) * 10
      const socket: [number, number, number] = [
        conn.position[0] + dir[0] * s,
        conn.position[1] + dir[1] * s,
        conn.position[2] + dir[2] * s,
      ]
      const corner: Corner = { id: uid('k'), jointPos: [...conn.position], socketPos: socket, dir }
      const socketExists = state.design.connectors.some(c => pk(c.position) === pk(socket))
      const newConnectors = socketExists
        ? state.design.connectors
        : [...state.design.connectors, {
            id: uid('c'), type: 1, position: socket,
            direction: [4, 0, 0, 0] as [number, number, number, number],
            visible: true, bitmask: 4095, id1: 0, id2: 0,
          }]
      return {
        ...state,
        diagonal: false, // one-shot: clear the 45° mode after placing a corner
        design: {
          ...state.design,
          corners: [...state.design.corners, corner],
          connectors: newConnectors,
        },
      }
    }
    case 'FLIP_CORNER': {
      const corner = state.design.corners.find(cn => cn.id === action.cornerId)
      if (!corner) return state
      const d = corner.dir
      const flipped = !!corner.flip
      // the diagonal tube attached to this corner
      const tube = flipped
        ? state.design.tubes.find(t => pk(tubeFarConnector(t)) === pk(corner.jointPos))
        : state.design.tubes.find(t => pk(t.position) === pk(corner.socketPos))
      if (!tube) {
        return { ...state, toast: 'toast.attachTubeFirst' }
      }
      const stub = Math.hypot(
        corner.socketPos[0] - corner.jointPos[0],
        corner.socketPos[1] - corner.jointPos[1],
        corner.socketPos[2] - corner.jointPos[2],
      )
      const Lspan = (tube.length + CONNECTOR_SIZE) * 10
      const add = (p: [number, number, number], k: number): [number, number, number] =>
        [p[0] + d[0] * k, p[1] + d[1] * k, p[2] + d[2] * k]

      let newTube: Tube
      let newCorner: Corner
      if (!flipped) {
        // near → far:  P—stub—S—tube—F   becomes   P—tube—S'—stub—F
        const P = corner.jointPos
        const F = tubeFarConnector(tube)          // P + (stub+L)·d
        const Sprime = add(P, Lspan)              // P + L·d
        newTube = { ...tube, position: [...P] }   // tube now P → P+L·d = S'
        newCorner = { ...corner, flip: true, jointPos: Sprime, socketPos: F }
      } else {
        // far → near:  P—tube—S'—stub—F   becomes   P—stub—S—tube—F
        const P = [...tube.position] as [number, number, number] // endpoint
        const S = add(P, stub)                    // P + stub·d
        newTube = { ...tube, position: S }        // tube now S → F
        newCorner = { ...corner, flip: false, jointPos: P, socketPos: S }
      }
      const tubes = state.design.tubes.map(t => t.id === tube.id ? newTube : t)
      const corners = state.design.corners.map(cn => cn.id === corner.id ? newCorner : cn)
      const connectors = reconcileConnectors(state.design.connectors, tubes, corners)
      return { ...state, design: { ...state.design, tubes, corners, connectors } }
    }
    case 'ADD_PANEL': {
      if (!state.panelFirstTube) {
        return { ...state, panelFirstTube: action.tubeId }
      }
      const tubeA = state.design.tubes.find(t => t.id === state.panelFirstTube)
      const tubeB = state.design.tubes.find(t => t.id === action.tubeId)
      if (!tubeA || !tubeB || tubeA.id === tubeB.id) {
        return { ...state, panelFirstTube: null }
      }
      const corners = findPanelCorners(tubeA, tubeB, state.design.tubes)
      if (!corners) return { ...state, panelFirstTube: null }
      const cornerKey = corners.map(c => c.map(v => Math.round(v)).join(',')).sort().join('|')
      const duplicate = state.design.panels.some(p =>
        p.corners.map(c => c.map(v => Math.round(v)).join(',')).sort().join('|') === cornerKey
      )
      if (duplicate) return { ...state, panelFirstTube: null }
      const panelColor = state.selectedColor === 'random'
        ? COLOR_HEX[COLORS[Math.floor(Math.random() * COLORS.length)]]
        : COLOR_HEX[state.selectedColor]
      const panel: Panel = {
        id: uid('p'),
        corners,
        color: panelColor,
      }
      return {
        ...state,
        design: { ...state.design, panels: [...state.design.panels, panel] },
        panelFirstTube: null,
      }
    }
    case 'DELETE_PANEL':
      return {
        ...state,
        design: { ...state.design, panels: state.design.panels.filter(p => p.id !== action.panelId) },
      }
    case 'ROTATE_CURVE': {
      const tube = state.design.tubes.find(t => t.id === action.tubeId)
      if (!tube || !tube.curved || !tube.curveEnd) return state
      // rotate curveEnd 90° around the tube's start direction
      const d = tube.direction
      const mag = Math.sqrt(d[0] ** 2 + d[1] ** 2 + d[2] ** 2)
      const axis = [d[0] / mag, d[1] / mag, d[2] / mag]
      const ce = tube.curveEnd
      // Rodrigues rotation: 90° (or -90°)
      const angle = action.direction * Math.PI / 2
      const cos = Math.round(Math.cos(angle))
      const sin = Math.round(Math.sin(angle))
      // cross product axis × curveEnd
      const cx = axis[1] * ce[2] - axis[2] * ce[1]
      const cy = axis[2] * ce[0] - axis[0] * ce[2]
      const cz = axis[0] * ce[1] - axis[1] * ce[0]
      const dot = axis[0] * ce[0] + axis[1] * ce[1] + axis[2] * ce[2]
      const newCE: [number, number, number] = [
        Math.round(ce[0] * cos + cx * sin + axis[0] * dot * (1 - cos)),
        Math.round(ce[1] * cos + cy * sin + axis[1] * dot * (1 - cos)),
        Math.round(ce[2] * cos + cz * sin + axis[2] * dot * (1 - cos)),
      ]
      // recompute endpoint: remove old connector if orphaned, add new one
      const oldEnd = computeCurvedEndpoint(tube.position, tube.direction, tube.curveEnd, tube.length)
      const newEnd = computeCurvedEndpoint(tube.position, tube.direction, newCE, tube.length)
      const updatedTube = { ...tube, curveEnd: newCE }
      const newTubes = state.design.tubes.map(t => t.id === tube.id ? updatedTube : t)
      // check if old endpoint still used
      const oldKey = oldEnd.map(v => Math.round(v)).join(',')
      const newKey = newEnd.map(v => Math.round(v)).join(',')
      let conns = state.design.connectors
      if (oldKey !== newKey) {
        const oldStillUsed = newTubes.some(t => {
          const [e1, e2] = tubeEndpoints(t)
          return pk(e1) === oldKey || pk(e2) === oldKey
        })
        if (!oldStillUsed) conns = conns.filter(c => pk(c.position) !== oldKey)
        if (!conns.some(c => pk(c.position) === newKey)) {
          conns = [...conns, { id: uid('c'), type: 1, position: newEnd, direction: [4, 0, 0, 0] as [number, number, number, number], visible: true, bitmask: 4095, id1: 0, id2: 0 }]
        }
      }
      return { ...state, design: { ...state.design, tubes: newTubes, connectors: conns } }
    }
    case 'EDIT_TUBE_COLOR': {
      const colorId = colorToId[action.color]
      return {
        ...state,
        design: {
          ...state.design,
          tubes: state.design.tubes.map(t =>
            t.id === action.tubeId ? { ...t, color: action.color, colorId } : t
          ),
        },
      }
    }
    case 'EDIT_PANEL_COLOR':
      return {
        ...state,
        design: {
          ...state.design,
          panels: state.design.panels.map(p =>
            p.id === action.panelId ? { ...p, color: action.color } : p
          ),
        },
      }
    case 'FLIP_PANEL':
      return {
        ...state,
        design: {
          ...state.design,
          panels: state.design.panels.map(p =>
            p.id === action.panelId ? { ...p, normalFlip: !p.normalFlip } : p
          ),
        },
      }
    case 'SET_PANEL_MATERIAL':
      return {
        ...state,
        design: {
          ...state.design,
          panels: state.design.panels.map(p =>
            p.id === action.panelId ? { ...p, material: action.material } : p
          ),
        },
      }
    case 'TOGGLE_RAINBOW_DIR':
      return {
        ...state,
        design: {
          ...state.design,
          panels: state.design.panels.map(p =>
            p.id === action.panelId ? { ...p, rainbowVertical: !p.rainbowVertical } : p
          ),
        },
      }
    case 'ADD_SLIDE': {
      if (!state.slideFirstTube) {
        return { ...state, slideFirstTube: action.tubeId }
      }
      const topTube = state.design.tubes.find(t => t.id === state.slideFirstTube)
      const handleTube = state.design.tubes.find(t => t.id === action.tubeId)
      if (!topTube || !handleTube || topTube.id === handleTube.id) {
        return { ...state, slideFirstTube: null }
      }
      // top tube should be horizontal, handle tube should be vertical
      const tDir = topTube.direction
      const isHoriz = Math.abs(tDir[1]) < 0.01
      const hDir = handleTube.direction
      const isVert = Math.abs(hDir[0]) < 0.01 && Math.abs(hDir[2]) < 0.01 && Math.abs(hDir[1]) > 0.01
      if (!isHoriz || !isVert) return { ...state, slideFirstTube: null }
      const color = state.selectedColor === 'random'
        ? COLOR_HEX[COLORS[Math.floor(Math.random() * COLORS.length)]]
        : COLOR_HEX[state.selectedColor]
      const slide: Slide = { id: uid('sl'), topTubeId: topTube.id, handleTubeId: handleTube.id, color }
      return {
        ...state,
        slideFirstTube: null,
        design: { ...state.design, slides: [...state.design.slides, slide] },
      }
    }
    case 'FLIP_SLIDE':
      return {
        ...state,
        design: {
          ...state.design,
          slides: state.design.slides.map(s =>
            s.id === action.slideId ? { ...s, flip: !s.flip } : s
          ),
        },
      }
    case 'EDIT_SLIDE_COLOR':
      return {
        ...state,
        design: {
          ...state.design,
          slides: state.design.slides.map(s =>
            s.id === action.slideId ? { ...s, color: action.color } : s
          ),
        },
      }
    case 'ADD_BRIDGE': {
      if (!state.bridgeFirstTube) {
        return { ...state, bridgeFirstTube: action.tubeId }
      }
      const tubeA = state.design.tubes.find(t => t.id === state.bridgeFirstTube)
      const tubeB = state.design.tubes.find(t => t.id === action.tubeId)
      if (!tubeA || !tubeB || tubeA.id === tubeB.id) {
        return { ...state, bridgeFirstTube: null }
      }
      // the two tubes must be parallel
      const norm = (d: [number, number, number, number]) => {
        const m = Math.hypot(d[0], d[1], d[2]) || 1
        return [d[0] / m, d[1] / m, d[2] / m]
      }
      const na = norm(tubeA.direction), nb = norm(tubeB.direction)
      const dot = Math.abs(na[0] * nb[0] + na[1] * nb[1] + na[2] * nb[2])
      if (dot < 0.99) return { ...state, bridgeFirstTube: null, toast: 'Bridge needs two parallel tubes.' }
      const color = state.selectedColor === 'random'
        ? COLOR_HEX[COLORS[Math.floor(Math.random() * COLORS.length)]]
        : COLOR_HEX[state.selectedColor]
      const bridge: Bridge = { id: uid('br'), tubeAId: tubeA.id, tubeBId: tubeB.id, color }
      return {
        ...state,
        bridgeFirstTube: null,
        design: { ...state.design, bridges: [...state.design.bridges, bridge] },
      }
    }
    case 'EDIT_BRIDGE_COLOR':
      return {
        ...state,
        design: {
          ...state.design,
          bridges: state.design.bridges.map(b =>
            b.id === action.bridgeId ? { ...b, color: action.color } : b
          ),
        },
      }
    case 'CLEAR':
      return { ...initialState }
    default:
      return state
  }
}

const HISTORY_LIMIT = 50

function reducer(state: DesignState, action: DesignAction): DesignState {
  if (action.type === 'UNDO') {
    if (state.past.length === 0) return state
    const previous = state.past[state.past.length - 1]
    return restoreDesign({
      ...state,
      past: state.past.slice(0, -1),
      future: [state.design, ...state.future].slice(0, HISTORY_LIMIT),
    }, previous)
  }
  if (action.type === 'REDO') {
    if (state.future.length === 0) return state
    const next = state.future[0]
    return restoreDesign({
      ...state,
      past: [...state.past, state.design].slice(-HISTORY_LIMIT),
      future: state.future.slice(1),
    }, next)
  }

  const next = reduceState(state, action)
  if (action.type === 'SET_DESIGN' || action.type === 'LOAD_PREVIEW') {
    return { ...next, past: [], future: [] }
  }
  if (next.design === state.design) return next
  return {
    ...next,
    past: [...state.past, state.design].slice(-HISTORY_LIMIT),
    future: [],
  }
}

const initialState: DesignState = {
  design: {
    tubes: [],
    connectors: [{
      id: 'c_origin',
      type: 1,
      position: [0, 0, 0],
      direction: [4, 0, 0, 0],
      visible: true,
      bitmask: 4095,
      id1: 0,
      id2: 0,
    }],
    panels: [],
    slides: [],
    corners: [],
    bridges: [],
  },
  past: [],
  future: [],
  selectedColor: 'random',
  selectedLength: 35,
  selectedId: null,
  selectedIds: [],
  highlightedIds: [],
  panelFirstTube: null,
  slideFirstTube: null,
  bridgeFirstTube: null,
  diagonal: false,
  curved: false,
  toast: null,
}

/** Pure migration entry points. These do not alter the React provider path. */
export function initialDesignState(): DesignState {
  return structuredClone(initialState)
}

export function resetDesignIdSequence(idSeed: number): void {
  idSeq = idSeed
  _seq = 0
}

export function reduceDesignState(
  state: DesignState,
  action: DesignAction,
): DesignState {
  return reducer(state, action)
}

const STORAGE_KEY = 'quadro-autosave'

function loadCached(): State | null {
  try {
    const raw = localStorage.getItem(STORAGE_KEY)
    if (raw) {
      const parsed = JSON.parse(raw)
      if (parsed.design && !parsed.design.panels) parsed.design.panels = []
      if (parsed.design && !parsed.design.slides) parsed.design.slides = []
      if (parsed.design && !parsed.design.corners) parsed.design.corners = []
      if (parsed.design && !parsed.design.bridges) parsed.design.bridges = []
      return parsed
    }
  } catch { /* ignore */ }
  return null
}

function saveCache(state: State) {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify({
      design: state.design,
      selectedColor: state.selectedColor,
      selectedLength: state.selectedLength,
    }))
  } catch { /* ignore */ }
}

const PREVIEW_VIEW_ACTIONS = new Set<Action['type']>([
  'LOAD_PREVIEW',
  'SELECT',
  'SELECT_MANY',
  'SET_HIGHLIGHT',
  'SET_TOAST',
  'DISMISS_TOAST',
])

function isPreviewMode() {
  return typeof window !== 'undefined'
    && new URLSearchParams(window.location.search).get('preview') === '1'
}

const Ctx = createContext<{
  state: State
  dispatch: Dispatch<Action>
  preview: boolean
}>({ state: initialState, dispatch: () => {}, preview: false })

export function DesignProvider({ children }: { children: ReactNode }) {
  const preview = isPreviewMode()
  const [state, rawDispatch] = useReducer(reducer, initialState, () => {
    if (preview) return initialState
    const cached = loadCached()
    return cached ? { ...initialState, ...cached } : initialState
  })
  const dispatch = useCallback<Dispatch<Action>>(action => {
    if (!preview || PREVIEW_VIEW_ACTIONS.has(action.type)) {
      rawDispatch(action)
    } else {
      rawDispatch({ type: 'SET_TOAST', message: 'toast.previewReadOnly' })
    }
  }, [preview])
  useEffect(() => {
    if (!preview) saveCache(state)
  }, [preview, state])
  return <Ctx.Provider value={{ state, dispatch, preview }}>{children}</Ctx.Provider>
}

export function useDesign() {
  return useContext(Ctx)
}
