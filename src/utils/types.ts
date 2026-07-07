export type TubeColor = 'red' | 'green' | 'blue' | 'yellow'
export type SelectedColor = TubeColor | 'random'

export const TUBE_LENGTHS = [15, 25, 35] as const
export type TubeLength = (typeof TUBE_LENGTHS)[number]

export const COLOR_MAP: Record<number, TubeColor> = {
  2: 'red', 3: 'green', 4: 'blue', 5: 'yellow',
}

export const COLOR_HEX: Record<TubeColor, string> = {
  red: '#e53e3e', green: '#38a169', blue: '#3182ce', yellow: '#ecc94b',
}

export const CONNECTOR_COLOR_IDS: Record<TubeColor, number> = {
  red: 6, green: 7, blue: 8, yellow: 9,
}

export const DIRECTIONS = [
  { label: '+X', vec: [1, 0, 0] },
  { label: '-X', vec: [-1, 0, 0] },
  { label: '+Y (Up)', vec: [0, 1, 0] },
  { label: '-Y (Down)', vec: [0, -1, 0] },
  { label: '+Z', vec: [0, 0, 1] },
  { label: '-Z', vec: [0, 0, -1] },
] as const

export interface Tube {
  id: string
  colorId: number
  color: TubeColor
  position: [number, number, number]
  direction: [number, number, number, number]
  length: number
  visible: boolean
  curved?: boolean
  curveEnd?: [number, number, number] // end direction (unit), perpendicular to start direction
}

export interface Connector {
  id: string
  type: number
  position: [number, number, number]
  direction: [number, number, number, number]
  visible: boolean
  bitmask: number
  id1: number
  id2: number
}

export type PanelMaterial = 'solid' | 'glass' | 'net' | 'climb' | 'mirror' | 'rainbow' | 'trampoline'

export interface Panel {
  id: string
  corners: [[number, number, number], [number, number, number], [number, number, number], [number, number, number]]
  color: string
  normalFlip?: boolean
  material?: PanelMaterial
  rainbowVertical?: boolean // rainbow stripes run vertically instead of horizontally
}

export interface Slide {
  id: string
  topTubeId: string
  handleTubeId: string
  color: string
  flip?: boolean
}

/**
 * 45° connector piece: a short rigid component. One end (joint) plugs into an
 * existing connector; it extends a stub of (√2−1)/2·span along the diagonal and
 * ends in a socket — a new connector that normal tubes attach to at 45°.
 */
export interface Corner {
  id: string
  jointPos: [number, number, number]   // connector it plugs into
  socketPos: [number, number, number]  // the new connector it creates
  dir: [number, number, number]        // unit direction joint → socket
  flip?: boolean                       // stub at far end of the diagonal tube instead of near the joint
}

/** Hanging bridge: a sagging deck slung between two parallel tubes. */
export interface Bridge {
  id: string
  tubeAId: string
  tubeBId: string
  color: string
}

export interface Design {
  tubes: Tube[]
  connectors: Connector[]
  panels: Panel[]
  slides: Slide[]
  corners: Corner[]
  bridges: Bridge[]
}

export const SCALE = 0.001 // QDF units to scene units (1 unit = 0.1cm, so 1000 = 1m in scene)

export const CONNECTOR_SIZE = 5 // connector is 5cm, adds to tube span

export function computeTubeEndpoint(
  pos: [number, number, number],
  dir: [number, number, number, number],
  lengthCm: number,
): [number, number, number] {
  const lengthUnits = lengthCm * 10
  const mag = Math.sqrt(dir[0] ** 2 + dir[1] ** 2 + dir[2] ** 2)
  if (mag === 0) return [...pos]
  const nx = dir[0] / mag, ny = dir[1] / mag, nz = dir[2] / mag
  return [
    pos[0] + nx * lengthUnits,
    pos[1] + ny * lengthUnits,
    pos[2] + nz * lengthUnits,
  ]
}

export function computeCurvedEndpoint(
  pos: [number, number, number],
  dir: [number, number, number, number],
  curveEnd: [number, number, number],
  radiusCm: number,
): [number, number, number] {
  // half-circle: start going in dir, end going in curveEnd
  // endpoint = pos + radius*(normalize(dir) + curveEnd)
  const r = (radiusCm + CONNECTOR_SIZE) * 10
  const mag = Math.sqrt(dir[0] ** 2 + dir[1] ** 2 + dir[2] ** 2)
  if (mag === 0) return [...pos]
  const nx = dir[0] / mag, ny = dir[1] / mag, nz = dir[2] / mag
  return [
    pos[0] + r * (nx + curveEnd[0]),
    pos[1] + r * (ny + curveEnd[1]),
    pos[2] + r * (nz + curveEnd[2]),
  ]
}

export const DIAGONAL_STUB_FACTOR = (Math.SQRT2 - 1) / 2

/** Position of the connector at the far end of any tube (straight or curved). */
export function tubeFarConnector(t: Tube): [number, number, number] {
  if (t.curved && t.curveEnd) return computeCurvedEndpoint(t.position, t.direction, t.curveEnd, t.length)
  return computeTubeEndpoint(t.position, t.direction, t.length + CONNECTOR_SIZE)
}

