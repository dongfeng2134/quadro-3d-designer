import { createContext, useContext, useReducer, useEffect, type Dispatch, type ReactNode } from 'react'
import type { Design, Tube, Connector, Panel, TubeColor, TubeLength, SelectedColor } from '../utils/types'
import { SCALE, COLOR_MAP, COLOR_HEX, CONNECTOR_SIZE, computeTubeEndpoint } from '../utils/types'

const COLORS: TubeColor[] = ['red', 'green', 'blue', 'yellow']

function leastUsedColor(tubes: Tube[], connPos: [number, number, number]): TubeColor {
  const pk = (p: [number, number, number]) => p.map(v => Math.round(v)).join(',')
  const key = pk(connPos)
  const counts: Record<TubeColor, number> = { red: 0, green: 0, blue: 0, yellow: 0 }
  for (const t of tubes) {
    const end = computeTubeEndpoint(t.position, t.direction, t.length + CONNECTOR_SIZE)
    if (pk(t.position) === key || pk(end) === key) counts[t.color]++
  }
  const min = Math.min(...COLORS.map(c => counts[c]))
  const candidates = COLORS.filter(c => counts[c] === min)
  return candidates[Math.floor(Math.random() * candidates.length)]
}

function tubeEndpoints(t: Tube): [[number, number, number], [number, number, number]] {
  return [t.position, computeTubeEndpoint(t.position, t.direction, t.length + CONNECTOR_SIZE)]
}

const pk = (p: [number, number, number]) => p.map(v => Math.round(v)).join(',')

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

  // 4th corner = aOther + bOther - shared
  const fourth: [number, number, number] = [
    aOther[0] + bOther[0] - shared[0],
    aOther[1] + bOther[1] - shared[1],
    aOther[2] + bOther[2] - shared[2],
  ]

  // order: shared -> aOther -> fourth -> bOther (rectangle winding)
  return [shared, aOther, fourth, bOther]
}

interface State {
  design: Design
  selectedColor: SelectedColor
  selectedLength: TubeLength
  selectedId: string | null
  panelFirstTube: string | null
}

type Action =
  | { type: 'SET_DESIGN'; design: Design }
  | { type: 'SET_COLOR'; color: SelectedColor }
  | { type: 'SET_LENGTH'; length: TubeLength }
  | { type: 'SELECT'; id: string | null }
  | { type: 'DELETE_SELECTED' }
  | { type: 'ADD_TUBE'; connectorId: string; direction: [number, number, number] }
  | { type: 'ADD_PANEL'; tubeId: string }
  | { type: 'DELETE_PANEL'; panelId: string }
  | { type: 'CLEAR' }

const colorToId: Record<TubeColor, number> = { red: 2, green: 3, blue: 4, yellow: 5 }

let idSeq = Date.now()
const uid = (p: string) => `${p}_${idSeq++}`

const PANEL_COLORS = ['#e2c07a', '#c4a86a', '#d4b87a', '#b89860']

function reducer(state: State, action: Action): State {
  switch (action.type) {
    case 'SET_DESIGN':
      return { ...state, design: action.design, selectedId: null, panelFirstTube: null }
    case 'SET_COLOR':
      return { ...state, selectedColor: action.color }
    case 'SET_LENGTH':
      return { ...state, selectedLength: action.length }
    case 'SELECT':
      return { ...state, selectedId: action.id, panelFirstTube: null }
    case 'DELETE_SELECTED': {
      if (!state.selectedId) return state
      const isPanel = state.design.panels.some(p => p.id === state.selectedId)
      if (isPanel) {
        return {
          ...state,
          design: { ...state.design, panels: state.design.panels.filter(p => p.id !== state.selectedId) },
          selectedId: null,
        }
      }
      const isTube = state.design.tubes.some(t => t.id === state.selectedId)
      if (!isTube) return state
      const newTubes = state.design.tubes.filter(t => t.id !== state.selectedId)
      const connectedPositions = new Set<string>()
      for (const t of newTubes) {
        connectedPositions.add(t.position.join(','))
        const end = computeTubeEndpoint(t.position, t.direction, t.length + CONNECTOR_SIZE)
        connectedPositions.add(end.join(','))
      }
      let newConnectors = state.design.connectors.filter(
        c => connectedPositions.has(c.position.join(','))
      )
      if (newTubes.length === 0 && newConnectors.length === 0) {
        newConnectors = [{ id: 'c_origin', type: 1, position: [0, 0, 0], direction: [4, 0, 0, 0], visible: true, bitmask: 4095, id1: 0, id2: 0 }]
      }
      return {
        ...state,
        design: { tubes: newTubes, connectors: newConnectors, panels: state.design.panels },
        selectedId: null,
      }
    }
    case 'ADD_TUBE': {
      const conn = state.design.connectors.find(c => c.id === action.connectorId)
      if (!conn) return state
      const dir: [number, number, number, number] = [action.direction[0] * 4, action.direction[1] * 4, action.direction[2] * 4, 0]
      const lengthCm = state.selectedLength
      const color: TubeColor = state.selectedColor === 'random' ? leastUsedColor(state.design.tubes, conn.position) : state.selectedColor
      const newTube: Tube = {
        id: uid('t'),
        colorId: colorToId[color],
        color,
        position: [...conn.position],
        direction: dir,
        length: lengthCm,
        visible: true,
      }
      const endpoint = computeTubeEndpoint(conn.position, dir, lengthCm + CONNECTOR_SIZE)
      const newConn: Connector = {
        id: uid('c'),
        type: 1,
        position: endpoint,
        direction: [4, 0, 0, 0],
        visible: true,
        bitmask: 4095,
        id1: 0,
        id2: 0,
      }
      return {
        ...state,
        design: {
          ...state.design,
          tubes: [...state.design.tubes, newTube],
          connectors: [...state.design.connectors, newConn],
        },
      }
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
    case 'CLEAR':
      return { ...initialState }
    default:
      return state
  }
}

const initialState: State = {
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
  },
  selectedColor: 'random',
  selectedLength: 35,
  selectedId: null,
  panelFirstTube: null,
}

const STORAGE_KEY = 'quadro-autosave'

function loadCached(): State | null {
  try {
    const raw = localStorage.getItem(STORAGE_KEY)
    if (raw) {
      const parsed = JSON.parse(raw)
      if (parsed.design && !parsed.design.panels) parsed.design.panels = []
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

const Ctx = createContext<{ state: State; dispatch: Dispatch<Action> }>({ state: initialState, dispatch: () => {} })

export function DesignProvider({ children }: { children: ReactNode }) {
  const [state, dispatch] = useReducer(reducer, initialState, () => loadCached() ?? initialState)
  useEffect(() => { saveCache(state) }, [state])
  return <Ctx.Provider value={{ state, dispatch }}>{children}</Ctx.Provider>
}

export function useDesign() {
  return useContext(Ctx)
}
