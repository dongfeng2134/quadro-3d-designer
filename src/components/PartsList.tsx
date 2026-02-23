import { useMemo } from 'react'
import { Canvas } from '@react-three/fiber'
import * as THREE from 'three'
import type { TubeColor } from '../utils/types'
import { TUBE_LENGTHS, COLOR_HEX, SCALE, CONNECTOR_SIZE, computeTubeEndpoint } from '../utils/types'
import { useDesign } from '../store/designStore'

function normalizeDir(d: [number, number, number]): [number, number, number] {
  const mag = Math.sqrt(d[0] ** 2 + d[1] ** 2 + d[2] ** 2)
  if (mag === 0) return [0, 0, 0]
  return [Math.round(d[0] / mag), Math.round(d[1] / mag), Math.round(d[2] / mag)]
}

function connectorShapeKey(dirs: [number, number, number][]): string {
  const n = dirs.length
  if (n <= 1) return '1-end'
  let opposites = 0
  for (let i = 0; i < n; i++)
    for (let j = i + 1; j < n; j++) {
      const [a, b] = [dirs[i], dirs[j]]
      if (a[0] + b[0] === 0 && a[1] + b[1] === 0 && a[2] + b[2] === 0) opposites++
    }
  if (n === 2) return opposites ? '2-straight' : '2-L'
  if (n === 3) return opposites ? '3-T' : '3-corner'
  if (n === 4) {
    if (opposites === 2) return '4-cross'
    if (opposites === 1) return '4-Tcross'
    return '4-corner'
  }
  if (n === 5) return '5-way'
  return '6-way'
}

function shapeLabel(dirs: [number, number, number][]): string {
  const n = dirs.length
  if (n <= 1) return '1-Way End Cap'
  if (n === 2) {
    const [a, b] = dirs
    return (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]) < -0.5 ? '2-Way Straight' : '2-Way L-Bend'
  }
  if (n === 3) {
    const hasOpp = dirs.some((a, i) => dirs.some((b, j) => i !== j && a[0] + b[0] === 0 && a[1] + b[1] === 0 && a[2] + b[2] === 0))
    return hasOpp ? '3-Way T-Joint' : '3-Way Corner'
  }
  if (n === 4) {
    let opp = 0
    for (let i = 0; i < n; i++) for (let j = i + 1; j < n; j++) {
      const [a, b] = [dirs[i], dirs[j]]
      if (a[0] + b[0] === 0 && a[1] + b[1] === 0 && a[2] + b[2] === 0) opp++
    }
    if (opp === 2) return '4-Way Cross'
    if (opp === 1) return '4-Way T-Cross'
    return '4-Way Corner'
  }
  if (n === 5) return '5-Way Joint'
  return '6-Way Joint'
}

const CANONICAL_DIRS: Record<string, [number, number, number][]> = {
  '1-end': [[0, 1, 0]],
  '2-straight': [[0, 1, 0], [0, -1, 0]],
  '2-L': [[0, 1, 0], [1, 0, 0]],
  '3-T': [[1, 0, 0], [-1, 0, 0], [0, 1, 0]],
  '3-corner': [[1, 0, 0], [0, 1, 0], [0, 0, 1]],
  '4-cross': [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]],
  '4-Tcross': [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, 0, 1]],
  '4-corner': [[1, 0, 0], [0, 1, 0], [0, 0, 1], [0, 0, -1]],
  '5-way': [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, 0, 1], [0, 0, -1]],
  '6-way': [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]],
}

function ConnectorIcon({ dirs }: { dirs: [number, number, number][] }) {
  return (
    <Canvas camera={{ position: [2.2, 1.8, 2.2], fov: 40 }} style={{ width: 36, height: 36, flexShrink: 0 }} gl={{ alpha: true }}>
      <ambientLight intensity={0.8} />
      <directionalLight position={[3, 3, 3]} intensity={0.6} />
      <mesh>
        <sphereGeometry args={[0.3, 12, 12]} />
        <meshStandardMaterial color="#888" metalness={0.5} roughness={0.3} />
      </mesh>
      {dirs.map((d, i) => {
        const len = 0.7
        const pos: [number, number, number] = [d[0] * len * 0.5, d[1] * len * 0.5, d[2] * len * 0.5]
        let rx = 0, rz = 0
        if (d[1] !== 0) { rz = d[1] > 0 ? 0 : Math.PI }
        else if (d[0] !== 0) { rz = d[0] > 0 ? -Math.PI / 2 : Math.PI / 2 }
        else { rx = d[2] > 0 ? Math.PI / 2 : -Math.PI / 2 }
        return (
          <mesh key={i} position={pos} rotation={[rx, 0, rz]}>
            <cylinderGeometry args={[0.1, 0.1, len, 8]} />
            <meshStandardMaterial color="#aaa" metalness={0.3} roughness={0.4} />
          </mesh>
        )
      })}
    </Canvas>
  )
}

function ColorDot({ color }: { color: string }) {
  return <span className="w-2 h-2 rounded-full inline-block flex-shrink-0" style={{ backgroundColor: color }} />
}

const HEX_TO_NAME: Record<string, string> = Object.fromEntries(
  Object.entries(COLOR_HEX).map(([k, v]) => [v, k])
)

export default function PartsList() {
  const { state } = useDesign()
  const { tubes, connectors, panels } = state.design

  const { tubeGroups, connShapes, panelGroups } = useMemo(() => {
    // Tubes: group by length, then by color
    const tg = new Map<number, Map<TubeColor, number>>()
    for (const t of tubes) {
      if (!tg.has(t.length)) tg.set(t.length, new Map())
      const cm = tg.get(t.length)!
      cm.set(t.color, (cm.get(t.color) || 0) + 1)
    }

    // Connectors
    const posKey = (p: [number, number, number]) => p.map(v => Math.round(v)).join(',')
    const connDirs = new Map<string, [number, number, number][]>()
    for (const c of connectors) connDirs.set(posKey(c.position), [])
    for (const t of tubes) {
      const dir3 = normalizeDir([t.direction[0], t.direction[1], t.direction[2]])
      const negDir: [number, number, number] = [-dir3[0], -dir3[1], -dir3[2]]
      const startKey = posKey(t.position)
      const end = computeTubeEndpoint(t.position, t.direction, t.length + CONNECTOR_SIZE)
      const endKey = posKey(end)
      connDirs.get(startKey)?.push(dir3)
      connDirs.get(endKey)?.push(negDir)
    }
    const shapes = new Map<string, { dirs: [number, number, number][]; label: string; count: number }>()
    for (const dirs of connDirs.values()) {
      const key = connectorShapeKey(dirs)
      if (!shapes.has(key)) shapes.set(key, { dirs: CANONICAL_DIRS[key] || [[0, 1, 0]], label: shapeLabel(dirs), count: 0 })
      shapes.get(key)!.count++
    }

    // Panels: group by size (AxB), then by color
    const pg = new Map<string, Map<string, number>>()
    for (const p of panels) {
      const c = p.corners.map(pt => new THREE.Vector3(pt[0], pt[1], pt[2]))
      const w = Math.round(c[0].distanceTo(c[1]) / 10)
      const h = Math.round(c[0].distanceTo(c[3]) / 10)
      const dims = [Math.min(w, h), Math.max(w, h)]
      const sizeKey = `${dims[0]}×${dims[1]}cm`
      if (!pg.has(sizeKey)) pg.set(sizeKey, new Map())
      const cm = pg.get(sizeKey)!
      cm.set(p.color, (cm.get(p.color) || 0) + 1)
    }

    return {
      tubeGroups: [...tg.entries()].sort(([a], [b]) => a - b),
      connShapes: [...shapes.values()].sort((a, b) => a.dirs.length - b.dirs.length),
      panelGroups: [...pg.entries()].sort(),
    }
  }, [tubes, connectors, panels])

  const total = tubes.length + connectors.length + panels.length
  if (total === 0) return null

  return (
    <div className="w-56 bg-gray-900 text-white p-4 overflow-y-auto border-l border-gray-800">
      <div className="text-[10px] uppercase tracking-wider text-gray-500 mb-3">Parts List</div>

      {tubeGroups.length > 0 && (
        <div className="mb-4">
          <div className="text-xs font-semibold text-gray-300 mb-1.5">Tubes ({tubes.length})</div>
          {tubeGroups.map(([length, colorMap]) => (
            <div key={length} className="mb-1.5">
              <div className="text-xs text-gray-300 font-medium">{length}cm</div>
              {[...colorMap.entries()].map(([color, count]) => (
                <div key={color} className="flex items-center gap-1.5 text-xs py-0.5 pl-3">
                  <ColorDot color={COLOR_HEX[color]} />
                  <span className="text-gray-400 capitalize">{color}</span>
                  <span className="ml-auto text-gray-500">×{count}</span>
                </div>
              ))}
            </div>
          ))}
        </div>
      )}

      {connShapes.length > 0 && (
        <div className="mb-4">
          <div className="text-xs font-semibold text-gray-300 mb-1.5">Connectors ({connectors.length})</div>
          {connShapes.map((s, i) => (
            <div key={i} className="flex items-center gap-2 text-xs py-0.5">
              <ConnectorIcon dirs={s.dirs} />
              <span className="text-gray-300">{s.label}</span>
              <span className="ml-auto text-gray-500">×{s.count}</span>
            </div>
          ))}
        </div>
      )}

      {panelGroups.length > 0 && (
        <div className="mb-4">
          <div className="text-xs font-semibold text-gray-300 mb-1.5">Panels ({panels.length})</div>
          {panelGroups.map(([size, colorMap]) => (
            <div key={size} className="mb-1.5">
              <div className="text-xs text-gray-300 font-medium">{size}</div>
              {[...colorMap.entries()].map(([color, count]) => (
                <div key={color} className="flex items-center gap-1.5 text-xs py-0.5 pl-3">
                  <span className="w-2 h-2 rounded-sm inline-block flex-shrink-0" style={{ backgroundColor: color }} />
                  <span className="text-gray-400 capitalize">{HEX_TO_NAME[color] || color}</span>
                  <span className="ml-auto text-gray-500">×{count}</span>
                </div>
              ))}
            </div>
          ))}
        </div>
      )}

      <div className="pt-3 border-t border-gray-800">
        <div className="flex justify-between text-xs font-medium">
          <span>Total Parts</span>
          <span>{total}</span>
        </div>
      </div>
    </div>
  )
}
