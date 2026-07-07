import { useMemo, useState } from 'react'
import * as THREE from 'three'
import type { TubeColor } from '../utils/types'
import { COLOR_HEX, tubeFarConnector } from '../utils/types'
import { useDesign } from '../store/designStore'
import { useI18n } from '../i18n'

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
  if (n <= 1) return 'conn.1end'
  if (n === 2) {
    const [a, b] = dirs
    return (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]) < -0.5 ? 'conn.2straight' : 'conn.2L'
  }
  if (n === 3) {
    const hasOpp = dirs.some((a, i) => dirs.some((b, j) => i !== j && a[0] + b[0] === 0 && a[1] + b[1] === 0 && a[2] + b[2] === 0))
    return hasOpp ? 'conn.3T' : 'conn.3corner'
  }
  if (n === 4) {
    let opp = 0
    for (let i = 0; i < n; i++) for (let j = i + 1; j < n; j++) {
      const [a, b] = [dirs[i], dirs[j]]
      if (a[0] + b[0] === 0 && a[1] + b[1] === 0 && a[2] + b[2] === 0) opp++
    }
    if (opp === 2) return 'conn.4cross'
    if (opp === 1) return 'conn.4Tcross'
    return 'conn.4corner'
  }
  if (n === 5) return 'conn.5way'
  return 'conn.6way'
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

// 2D isometric icon — avoids spawning a WebGL context per row (Android caps the
// number of live contexts, which was crashing the main 3D scene).
function ConnectorIcon({ dirs }: { dirs: [number, number, number][] }) {
  const size = 36, c = size / 2, len = 11
  const proj = (d: [number, number, number]): [number, number] => {
    const px = (d[0] - d[2]) * 0.866
    const py = (d[0] + d[2]) * 0.5 - d[1]
    return [c + px * len, c + py * len]
  }
  return (
    <svg width={size} height={size} viewBox={`0 0 ${size} ${size}`} style={{ flexShrink: 0 }}>
      {dirs.map((d, i) => {
        const [x, y] = proj(d)
        return <line key={i} x1={c} y1={c} x2={x} y2={y} stroke="#9ca3af" strokeWidth={2} strokeLinecap="round" />
      })}
      <circle cx={c} cy={c} r={3.5} fill="#6b7280" />
    </svg>
  )
}

function ColorDot({ color }: { color: string }) {
  return <span className="w-2 h-2 rounded-full inline-block flex-shrink-0" style={{ backgroundColor: color }} />
}

const HEX_TO_NAME: Record<string, string> = Object.fromEntries(
  Object.entries(COLOR_HEX).map(([k, v]) => [v, k])
)

export default function PartsList() {
  const { state, dispatch } = useDesign()
  const { t } = useI18n()
  const { tubes, connectors, panels } = state.design
  const corners = state.design.corners ?? []
  // Default collapsed on small screens so the 3D scene gets the space.
  const [collapsed, setCollapsed] = useState(() =>
    typeof window !== 'undefined' && window.matchMedia('(max-width: 767px)').matches
  )

  const { tubeGroups, connShapes, panelGroups, tubeIds, connIdsByShape, panelIds, cornerCount, cornerIds } = useMemo(() => {
    // Tubes: group by length, then by color
    const tg = new Map<number, Map<TubeColor, number>>()
    const tubeIds = new Map<string, string[]>() // key: `${length}` and `${length}|${color}`
    const pushId = (m: Map<string, string[]>, key: string, id: string) => {
      if (!m.has(key)) m.set(key, [])
      m.get(key)!.push(id)
    }
    for (const t of tubes) {
      if (!tg.has(t.length)) tg.set(t.length, new Map())
      const cm = tg.get(t.length)!
      cm.set(t.color, (cm.get(t.color) || 0) + 1)
      pushId(tubeIds, `${t.length}`, t.id)
      pushId(tubeIds, `${t.length}|${t.color}`, t.id)
    }

    // Connectors. Every connector ball in the scene is counted. A 45° corner
    // plugs into its joint ball and reaches its socket ball, so it contributes a
    // port at BOTH (otherwise those balls look like stray 1-way caps). The corner
    // piece itself is listed as its own row below.
    const posKey = (p: [number, number, number]) => p.map(v => Math.round(v)).join(',')
    const posToConnId = new Map<string, string>()
    for (const c of connectors) posToConnId.set(posKey(c.position), c.id)
    const connDirs = new Map<string, [number, number, number][]>()
    for (const c of connectors) connDirs.set(posKey(c.position), [])
    for (const t of tubes) {
      const dir3 = normalizeDir([t.direction[0], t.direction[1], t.direction[2]])
      const startKey = posKey(t.position)
      const end = tubeFarConnector(t)
      const endKey = posKey(end)
      // The port at the far end faces back into the tube body. For a straight
      // tube that is -startDir; for a curved (bent) tube the far end arrives
      // along curveEnd, so the port faces -curveEnd.
      const farDir: [number, number, number] = t.curved && t.curveEnd
        ? normalizeDir([-t.curveEnd[0], -t.curveEnd[1], -t.curveEnd[2]])
        : [-dir3[0], -dir3[1], -dir3[2]]
      connDirs.get(startKey)?.push(dir3)
      connDirs.get(endKey)?.push(farDir)
    }
    for (const cn of corners) {
      const d = normalizeDir([cn.dir[0], cn.dir[1], cn.dir[2]])
      const negD: [number, number, number] = [-d[0], -d[1], -d[2]]
      connDirs.get(posKey(cn.jointPos))?.push(d)
      connDirs.get(posKey(cn.socketPos))?.push(negD)
    }
    const shapes = new Map<string, { dirs: [number, number, number][]; label: string; count: number; ids: string[] }>()
    for (const [pKey, dirs] of connDirs.entries()) {
      const key = connectorShapeKey(dirs)
      if (!shapes.has(key)) shapes.set(key, { dirs: CANONICAL_DIRS[key] || [[0, 1, 0]], label: shapeLabel(dirs), count: 0, ids: [] })
      const entry = shapes.get(key)!
      entry.count++
      const cid = posToConnId.get(pKey)
      if (cid) entry.ids.push(cid)
    }
    const connIdsByShape = new Map<string, string[]>()
    for (const [key, entry] of shapes.entries()) connIdsByShape.set(key, entry.ids)

    // Panels: group by size (AxB), then by color
    const pg = new Map<string, Map<string, number>>()
    const panelIds = new Map<string, string[]>() // key: `${size}` and `${size}|${color}`
    for (const p of panels) {
      const c = p.corners.map(pt => new THREE.Vector3(pt[0], pt[1], pt[2]))
      const w = Math.round(c[0].distanceTo(c[1]) / 10)
      const h = Math.round(c[0].distanceTo(c[3]) / 10)
      const dims = [Math.min(w, h), Math.max(w, h)]
      const sizeKey = `${dims[0]}×${dims[1]}cm`
      if (!pg.has(sizeKey)) pg.set(sizeKey, new Map())
      const cm = pg.get(sizeKey)!
      cm.set(p.color, (cm.get(p.color) || 0) + 1)
      pushId(panelIds, sizeKey, p.id)
      pushId(panelIds, `${sizeKey}|${p.color}`, p.id)
    }

    // key each connShape so the UI can reference its ids
    const connShapesArr = [...shapes.entries()]
      .map(([key, v]) => ({ ...v, key }))
      .sort((a, b) => b.dirs.length - a.dirs.length)

    return {
      tubeGroups: [...tg.entries()].sort(([a], [b]) => a - b),
      connShapes: connShapesArr,
      panelGroups: [...pg.entries()].sort(),
      tubeIds,
      connIdsByShape,
      panelIds,
      cornerCount: corners.length,
      cornerIds: corners.map(c => c.id),
    }
  }, [tubes, connectors, panels, corners])

  // a row is "active" when its id set matches the current highlight set
  const hlKey = [...state.highlightedIds].sort().join(',')
  const isActive = (ids: string[] | undefined) => !!ids && ids.length > 0 && [...ids].sort().join(',') === hlKey
  const highlight = (ids: string[] | undefined) => { if (ids && ids.length) dispatch({ type: 'SET_HIGHLIGHT', ids }) }

  const total = tubes.length + connectors.length + panels.length
  if (total === 0) return null

  return (
    <div className={`order-3 md:order-3 w-full md:w-56 bg-gray-900 text-white overflow-y-auto border-t md:border-t-0 md:border-l border-gray-800 flex-shrink-0 ${collapsed ? '' : 'max-h-[45vh] md:max-h-none'}`}>
      <button
        onClick={() => setCollapsed(c => !c)}
        className="w-full flex items-center justify-between p-3 md:p-4 text-[10px] uppercase tracking-wider text-gray-500 hover:text-gray-300 cursor-pointer"
      >
        <span>{t('parts.title')}</span>
        <span className="text-gray-400">{collapsed ? '▸' : '▾'}</span>
      </button>

      {!collapsed && (
      <div className="px-4 pb-4">

      {tubeGroups.length > 0 && (
        <div className="mb-4">
          <div className="text-xs font-semibold text-gray-300 mb-1.5">{t('parts.tubes')} ({tubes.length})</div>
          {tubeGroups.map(([length, colorMap]) => {
            const lengthTotal = [...colorMap.values()].reduce((s, n) => s + n, 0)
            return (
            <div key={length} className="mb-1.5">
              <div
                onClick={() => highlight(tubeIds.get(`${length}`))}
                className={`flex items-center text-xs font-medium rounded px-1 py-0.5 cursor-pointer hover:bg-gray-800 ${isActive(tubeIds.get(`${length}`)) ? 'bg-amber-500/15 text-amber-300' : 'text-gray-300'}`}
              >
                <span>{length}cm</span>
                <span className="ml-auto text-[11px] font-semibold text-sky-300 bg-sky-500/10 px-1.5 py-0.5 rounded">{lengthTotal}</span>
              </div>
              {[...colorMap.entries()].map(([color, count]) => (
                <div
                  key={color}
                  onClick={() => highlight(tubeIds.get(`${length}|${color}`))}
                  className={`flex items-center gap-1.5 text-xs py-0.5 pl-3 rounded cursor-pointer hover:bg-gray-800 ${isActive(tubeIds.get(`${length}|${color}`)) ? 'bg-amber-500/15' : ''}`}
                >
                  <ColorDot color={COLOR_HEX[color]} />
                  <span className="text-gray-400 capitalize">{t(`color.${color}`)}</span>
                  <span className="ml-auto text-gray-500">×{count}</span>
                </div>
              ))}
            </div>
            )
          })}
        </div>
      )}

      {(connShapes.length > 0 || cornerCount > 0) && (
        <div className="mb-4">
          <div className="text-xs font-semibold text-gray-300 mb-1.5">{t('parts.connectors')} ({connShapes.reduce((sum, x) => sum + x.count, 0) + cornerCount})</div>
          {connShapes.map((s) => {
            const ids = connIdsByShape.get(s.key)
            return (
              <div
                key={s.key}
                onClick={() => highlight(ids)}
                className={`flex items-center gap-2 text-xs py-0.5 rounded cursor-pointer hover:bg-gray-800 ${isActive(ids) ? 'bg-amber-500/15' : ''}`}
              >
                <ConnectorIcon dirs={s.dirs} />
                <span className={isActive(ids) ? 'text-amber-300' : 'text-gray-300'}>{t(s.label)}</span>
                <span className="ml-auto text-gray-500">×{s.count}</span>
              </div>
            )
          })}
          {cornerCount > 0 && (
            <div
              onClick={() => highlight(cornerIds)}
              className={`flex items-center gap-2 text-xs py-0.5 rounded cursor-pointer hover:bg-gray-800 ${isActive(cornerIds) ? 'bg-amber-500/15' : ''}`}
            >
              <span className="text-base leading-none" style={{ width: 36, textAlign: 'center', flexShrink: 0 }}>⤹</span>
              <span className={isActive(cornerIds) ? 'text-amber-300' : 'text-gray-300'}>{t('parts.corner45')}</span>
              <span className="ml-auto text-gray-500">×{cornerCount}</span>
            </div>
          )}
        </div>
      )}

      {panelGroups.length > 0 && (
        <div className="mb-4">
          <div className="text-xs font-semibold text-gray-300 mb-1.5">{t('parts.panels')} ({panels.length})</div>
          {panelGroups.map(([size, colorMap]) => (
            <div key={size} className="mb-1.5">
              <div
                onClick={() => highlight(panelIds.get(size))}
                className={`text-xs font-medium rounded px-1 py-0.5 cursor-pointer hover:bg-gray-800 ${isActive(panelIds.get(size)) ? 'bg-amber-500/15 text-amber-300' : 'text-gray-300'}`}
              >
                {size}
              </div>
              {[...colorMap.entries()].map(([color, count]) => (
                <div
                  key={color}
                  onClick={() => highlight(panelIds.get(`${size}|${color}`))}
                  className={`flex items-center gap-1.5 text-xs py-0.5 pl-3 rounded cursor-pointer hover:bg-gray-800 ${isActive(panelIds.get(`${size}|${color}`)) ? 'bg-amber-500/15' : ''}`}
                >
                  <span className="w-2 h-2 rounded-sm inline-block flex-shrink-0" style={{ backgroundColor: color }} />
                  <span className="text-gray-400 capitalize">{HEX_TO_NAME[color] ? t(`color.${HEX_TO_NAME[color]}`) : color}</span>
                  <span className="ml-auto text-gray-500">×{count}</span>
                </div>
              ))}
            </div>
          ))}
        </div>
      )}

      <div className="pt-3 border-t border-gray-800">
        <div className="flex justify-between text-xs font-medium">
          <span>{t('parts.total')}</span>
          <span>{total}</span>
        </div>
      </div>
      </div>
      )}
    </div>
  )
}
