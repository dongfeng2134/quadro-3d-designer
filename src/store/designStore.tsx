import { createContext, useContext, useReducer, type Dispatch, type ReactNode } from 'react'
import { Design, Tube, Connector, TubeColor, TubeLength, SCALE, COLOR_MAP, computeTubeEndpoint } from '../utils/types'

interface State {
  design: Design
  selectedColor: TubeColor
  selectedLength: TubeLength
  selectedId: string | null
  roomSize: [number, number, number]
  showRoom: boolean
}

type Action =
  | { type: 'SET_DESIGN'; design: Design }
  | { type: 'SET_COLOR'; color: TubeColor }
  | { type: 'SET_LENGTH'; length: TubeLength }
  | { type: 'SELECT'; id: string | null }
  | { type: 'DELETE_SELECTED' }
  | { type: 'ADD_TUBE'; connectorId: string; direction: [number, number, number] }
  | { type: 'SET_ROOM'; size: [number, number, number] }
  | { type: 'TOGGLE_ROOM' }

const colorToId: Record<TubeColor, number> = { red: 2, green: 3, blue: 4, yellow: 5 }

let idSeq = 1000
const uid = (p: string) => `${p}_${idSeq++}`

function reducer(state: State, action: Action): State {
  switch (action.type) {
    case 'SET_DESIGN':
      return { ...state, design: action.design, selectedId: null }
    case 'SET_COLOR':
      return { ...state, selectedColor: action.color }
    case 'SET_LENGTH':
      return { ...state, selectedLength: action.length }
    case 'SELECT':
      return { ...state, selectedId: action.id }
    case 'DELETE_SELECTED': {
      if (!state.selectedId) return state
      return {
        ...state,
        design: {
          tubes: state.design.tubes.filter(t => t.id !== state.selectedId),
          connectors: state.design.connectors.filter(c => c.id !== state.selectedId),
        },
        selectedId: null,
      }
    }
    case 'ADD_TUBE': {
      const conn = state.design.connectors.find(c => c.id === action.connectorId)
      if (!conn) return state
      const dir: [number, number, number, number] = [action.direction[0] * 4, action.direction[1] * 4, action.direction[2] * 4, 0]
      const lengthCm = state.selectedLength
      const newTube: Tube = {
        id: uid('t'),
        colorId: colorToId[state.selectedColor],
        color: state.selectedColor,
        position: [...conn.position],
        direction: dir,
        length: lengthCm,
        visible: true,
      }
      const endpoint = computeTubeEndpoint(conn.position, dir, lengthCm)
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
          tubes: [...state.design.tubes, newTube],
          connectors: [...state.design.connectors, newConn],
        },
      }
    }
    case 'SET_ROOM':
      return { ...state, roomSize: action.size }
    case 'TOGGLE_ROOM':
      return { ...state, showRoom: !state.showRoom }
    default:
      return state
  }
}

const initialState: State = {
  design: { tubes: [], connectors: [] },
  selectedColor: 'red',
  selectedLength: 35,
  selectedId: null,
  roomSize: [200, 200, 200],
  showRoom: false,
}

const Ctx = createContext<{ state: State; dispatch: Dispatch<Action> }>({ state: initialState, dispatch: () => {} })

export function DesignProvider({ children }: { children: ReactNode }) {
  const [state, dispatch] = useReducer(reducer, initialState)
  return <Ctx.Provider value={{ state, dispatch }}>{children}</Ctx.Provider>
}

export function useDesign() {
  return useContext(Ctx)
}
