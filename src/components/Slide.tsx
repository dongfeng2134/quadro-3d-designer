import { useState, useMemo } from 'react'
import * as THREE from 'three'
import type { Slide } from '../utils/types'
import { SCALE, CONNECTOR_SIZE, computeTubeEndpoint } from '../utils/types'
import { useDesign } from '../store/designStore'

const SEGS = 40
const THICK = 0.004
const WALL_H = 0.1
const WALL_THICK = 0.003
const RAIL_R = 0.003

function buildCurvePoints(topCenter: THREE.Vector3, slideDir: THREE.Vector3, topHeight: number) {
  const runLen = 1.3 // fixed 130cm
  const pts: THREE.Vector3[] = []
  for (let i = 0; i <= SEGS; i++) {
    const t = i / SEGS
    // smooth S-curve: cubic hermite — flat top, steep middle, flat landing
    const ease = t < 0.15
      ? topHeight * (1 - 2 * t * t / 0.15)
      : t > 0.85
        ? topHeight * 0.02 * (1 - t) / 0.15
        : topHeight * (1 - 0.3) * (1 - (t - 0.15) / 0.7) ** 2 + topHeight * 0.02
    pts.push(new THREE.Vector3(
      topCenter.x + slideDir.x * runLen * t,
      Math.max(ease, 0),
      topCenter.z + slideDir.z * runLen * t,
    ))
  }
  pts[pts.length - 1].y = 0
  // smooth the last few points to ground
  for (let i = SEGS - 3; i <= SEGS; i++) {
    const blend = (i - (SEGS - 3)) / 3
    pts[i].y *= 1 - blend * blend
  }
  return pts
}

export default function SlideMesh({ slide }: { slide: Slide }) {
  const { state, dispatch } = useDesign()
  const [hovered, setHovered] = useState(false)
  const isSelected = state.selectedIds.includes(slide.id)

  const topTube = state.design.tubes.find(t => t.id === slide.topTubeId)
  const handleTube = state.design.tubes.find(t => t.id === slide.handleTubeId)

  const meshData = useMemo(() => {
    if (!topTube || !handleTube) return null

    const sc = SCALE
    const topStart = topTube.position.map(v => v * sc) as [number, number, number]
    const topEnd = computeTubeEndpoint(topTube.position, topTube.direction, topTube.length + CONNECTOR_SIZE).map(v => v * sc) as [number, number, number]

    const width = new THREE.Vector3(...topStart).distanceTo(new THREE.Vector3(...topEnd))
    const widthDir = new THREE.Vector3(
      topEnd[0] - topStart[0], topEnd[1] - topStart[1], topEnd[2] - topStart[2]
    ).normalize()

    const topCenter = new THREE.Vector3(
      (topStart[0] + topEnd[0]) / 2, (topStart[1] + topEnd[1]) / 2, (topStart[2] + topEnd[2]) / 2,
    )

    const hStart = handleTube.position.map(v => v * sc) as [number, number, number]
    const hEnd = computeTubeEndpoint(handleTube.position, handleTube.direction, handleTube.length + CONNECTOR_SIZE).map(v => v * sc) as [number, number, number]
    const handleTop = new THREE.Vector3(...(hStart[1] > hEnd[1] ? hStart : hEnd))

    const up = new THREE.Vector3(0, 1, 0)
    const slideDir = new THREE.Vector3().crossVectors(widthDir, up).normalize()
    const handleOffset = new THREE.Vector3().subVectors(handleTop, topCenter)
    if (handleOffset.dot(slideDir) > 0) slideDir.negate()
    if (slide.flip) slideDir.negate()

    const topHeight = 0.6 // fixed 60cm
    const halfW = (width - CONNECTOR_SIZE * 10 * sc - 0.01) / 2 // narrower to avoid clipping
    const pts = buildCurvePoints(topCenter, slideDir, topHeight)

    // compute normals along curve
    const getNormal = (i: number) => {
      const prev = pts[Math.max(i - 1, 0)]
      const next = pts[Math.min(i + 1, SEGS)]
      const tangent = new THREE.Vector3().subVectors(next, prev).normalize()
      return new THREE.Vector3().crossVectors(tangent, widthDir).normalize()
    }

    // === Slide bed (top + bottom + edges) ===
    const bedPos: number[] = []
    const bedIdx: number[] = []
    const addQ = (a: number, b: number, c: number, d: number) => { bedIdx.push(a, b, c, b, d, c) }

    // top surface: 2 verts per row
    for (let i = 0; i <= SEGS; i++) {
      const p = pts[i]
      const l = new THREE.Vector3().copy(p).addScaledVector(widthDir, -halfW)
      const r = new THREE.Vector3().copy(p).addScaledVector(widthDir, halfW)
      bedPos.push(l.x, l.y, l.z, r.x, r.y, r.z)
    }
    // bottom surface
    const topV = (SEGS + 1) * 2
    for (let i = 0; i <= SEGS; i++) {
      const p = pts[i]
      const n = getNormal(i)
      const down = n.clone().multiplyScalar(-THICK)
      const l = new THREE.Vector3().copy(p).addScaledVector(widthDir, -halfW).add(down)
      const r = new THREE.Vector3().copy(p).addScaledVector(widthDir, halfW).add(down)
      bedPos.push(l.x, l.y, l.z, r.x, r.y, r.z)
    }
    // top faces
    for (let i = 0; i < SEGS; i++) { const b = i * 2; addQ(b, b + 1, b + 2, b + 3) }
    // bottom faces (flipped)
    for (let i = 0; i < SEGS; i++) { const b = topV + i * 2; addQ(b + 1, b, b + 3, b + 2) }
    // left edge
    for (let i = 0; i < SEGS; i++) { addQ(topV + i * 2, i * 2, topV + (i + 1) * 2, (i + 1) * 2) }
    // right edge
    for (let i = 0; i < SEGS; i++) { addQ(i * 2 + 1, topV + i * 2 + 1, (i + 1) * 2 + 1, topV + (i + 1) * 2 + 1) }

    const bedGeo = new THREE.BufferGeometry()
    bedGeo.setAttribute('position', new THREE.Float32BufferAttribute(bedPos, 3))
    bedGeo.setIndex(bedIdx)
    bedGeo.computeVertexNormals()

    // === Side walls (solid colored walls) ===
    const wallGeos: THREE.BufferGeometry[] = []
    for (const side of [-1, 1]) {
      const wp: number[] = []
      const wi: number[] = []
      const wOff = halfW * side
      // 4 verts per row: inner-bottom, inner-top, outer-top, outer-bottom
      for (let i = 0; i <= SEGS; i++) {
        const p = pts[i]
        const base = new THREE.Vector3().copy(p).addScaledVector(widthDir, wOff)
        const outer = base.clone().addScaledVector(widthDir, WALL_THICK * side)
        // wall height tapers: full at top, zero at bottom
        const t = i / SEGS
        const wh = WALL_H * Math.min(1, Math.max(0, (1 - t) * 5)) // fixed height, quick taper at end
        wp.push(
          base.x, base.y, base.z,
          base.x, base.y + wh, base.z,
          outer.x, outer.y + wh, outer.z,
          outer.x, outer.y, outer.z,
        )
      }
      for (let i = 0; i < SEGS; i++) {
        const b = i * 4
        // inner face
        if (side === -1) { wi.push(b, b + 1, b + 4, b + 1, b + 5, b + 4) }
        else { wi.push(b + 1, b, b + 5, b, b + 4, b + 5) }
        // outer face
        if (side === -1) { wi.push(b + 3, b + 2, b + 7, b + 2, b + 6, b + 7) }
        else { wi.push(b + 2, b + 3, b + 6, b + 3, b + 7, b + 6) }
        // top face
        wi.push(b + 1, b + 2, b + 5, b + 2, b + 6, b + 5)
      }
      const g = new THREE.BufferGeometry()
      g.setAttribute('position', new THREE.Float32BufferAttribute(wp, 3))
      g.setIndex(wi)
      g.computeVertexNormals()
      wallGeos.push(g)
    }

    // === Top rail (rounded tube along wall top edge) ===
    const railCurves: THREE.CatmullRomCurve3[] = []
    for (const side of [-1, 1]) {
      const rPts: THREE.Vector3[] = []
      for (let i = 0; i <= SEGS; i++) {
        const t = i / SEGS
        const wh = WALL_H * Math.min(1, Math.max(0, (1 - t) * 5))
        if (wh < 0.002) break
        const p = pts[i]
        const base = new THREE.Vector3().copy(p).addScaledVector(widthDir, (halfW + WALL_THICK * 0.5) * side)
        rPts.push(new THREE.Vector3(base.x, base.y + wh + RAIL_R, base.z))
      }
      if (rPts.length > 2) railCurves.push(new THREE.CatmullRomCurve3(rPts))
    }

    return { bedGeo, wallGeos, railCurves }
  }, [topTube, handleTube, slide.flip])

  if (!meshData) return null
  const { bedGeo, wallGeos, railCurves } = meshData

  const pointerHandlers = {
    onClick: (e: { stopPropagation: () => void; shiftKey?: boolean; metaKey?: boolean; ctrlKey?: boolean }) => { e.stopPropagation(); dispatch({ type: 'SELECT', id: slide.id, additive: !!(e.shiftKey || e.metaKey || e.ctrlKey) }) },
    onPointerOver: (e: { stopPropagation: () => void }) => { e.stopPropagation(); setHovered(true); document.body.style.cursor = 'pointer' },
    onPointerOut: () => { setHovered(false); document.body.style.cursor = 'auto' },
  }

  const color = isSelected ? '#ffffff' : slide.color
  const emissive = isSelected ? slide.color : hovered ? '#ffffff' : '#000000'
  const ei = isSelected ? 0.3 : hovered ? 0.15 : 0
  const matProps = { color, emissive, emissiveIntensity: ei, metalness: 0.15, roughness: 0.35, side: THREE.DoubleSide as THREE.Side }

  return (
    <group {...pointerHandlers}>
      <mesh geometry={bedGeo}>
        <meshStandardMaterial {...matProps} />
      </mesh>
      {wallGeos.map((g, i) => (
        <mesh key={`w${i}`} geometry={g}>
          <meshStandardMaterial {...matProps} />
        </mesh>
      ))}
      {railCurves.map((curve, i) => (
        <mesh key={`r${i}`}>
          <tubeGeometry args={[curve, 24, RAIL_R, 8, false]} />
          <meshStandardMaterial {...matProps} />
        </mesh>
      ))}
    </group>
  )
}
