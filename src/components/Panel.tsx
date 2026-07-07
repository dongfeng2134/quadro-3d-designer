import { useState, useMemo } from 'react'
import * as THREE from 'three'
import type { Panel } from '../utils/types'
import { SCALE, CONNECTOR_SIZE } from '../utils/types'
import { useDesign } from '../store/designStore'

const NOTCH_RADIUS = CONNECTOR_SIZE * 0.5 * 10 * SCALE
const THICKNESS = 0.003 // 3mm panel thickness

function createPanelShape(width: number, height: number, r: number): THREE.Shape {
  const shape = new THREE.Shape()
  shape.moveTo(r, 0)
  shape.lineTo(width - r, 0)
  shape.absarc(width, 0, r, Math.PI, Math.PI / 2, true)
  shape.lineTo(width, r)
  shape.lineTo(width, height - r)
  shape.absarc(width, height, r, -Math.PI / 2, -Math.PI, true)
  shape.lineTo(width - r, height)
  shape.lineTo(r, height)
  shape.absarc(0, height, r, 0, -Math.PI / 2, true)
  shape.lineTo(0, height - r)
  shape.lineTo(0, r)
  shape.absarc(0, 0, r, Math.PI / 2, 0, true)
  shape.closePath()
  return shape
}

function usePanelTransform(panel: Panel) {
  return useMemo(() => {
    const corners = panel.corners.map(
      c => new THREE.Vector3(c[0] * SCALE, c[1] * SCALE, c[2] * SCALE)
    )
    const edge1 = new THREE.Vector3().subVectors(corners[1], corners[0])
    const edge2 = new THREE.Vector3().subVectors(corners[3], corners[0])
    const normal = new THREE.Vector3().crossVectors(edge1, edge2).normalize()
    const sign = panel.normalFlip ? -1 : 1
    const offset = normal.clone().multiplyScalar(CONNECTOR_SIZE * 0.5 * 10 * SCALE * sign)
    const origin = corners[0].clone().add(offset)
    const w = edge1.length()
    const h = edge2.length()
    const xAxis = edge1.clone().normalize()
    const yAxis = edge2.clone().normalize()
    const mat4 = new THREE.Matrix4().makeBasis(xAxis, yAxis, normal)
    const quat = new THREE.Quaternion().setFromRotationMatrix(mat4)
    return { origin, w, h, quat, normal, xAxis, yAxis }
  }, [panel.corners, panel.normalFlip])
}

// Net: grid of naturally sagging ropes
function NetGeometry({ w, h }: { w: number; h: number }) {
  const { ropeCurves } = useMemo(() => {
    const spacing = 0.1 // 10cm
    const sag = 0.004
    const seeded = (a: number, b: number) => Math.sin(a * 127.1 + b * 311.7) * 0.5 + 0.5
    const ropes: THREE.CatmullRomCurve3[] = []

    for (let y = spacing; y < h; y += spacing) {
      const pts: THREE.Vector3[] = []
      const steps = Math.max(Math.round(w / 0.008), 4)
      for (let si = 0; si <= steps; si++) {
        const t = si / steps
        const sagAmt = Math.sin(t * Math.PI) * sag * (0.6 + 0.4 * seeded(y * 100, si))
        const wobble = (seeded(y * 73, si * 37) - 0.5) * 0.001
        pts.push(new THREE.Vector3(w * t, y + wobble, -sagAmt))
      }
      ropes.push(new THREE.CatmullRomCurve3(pts))
    }
    for (let x = spacing; x < w; x += spacing) {
      const pts: THREE.Vector3[] = []
      const steps = Math.max(Math.round(h / 0.008), 4)
      for (let si = 0; si <= steps; si++) {
        const t = si / steps
        const sagAmt = Math.sin(t * Math.PI) * sag * (0.6 + 0.4 * seeded(x * 100, si))
        const wobble = (seeded(x * 59, si * 43) - 0.5) * 0.001
        pts.push(new THREE.Vector3(x + wobble, h * t, -sagAmt))
      }
      ropes.push(new THREE.CatmullRomCurve3(pts))
    }

    return { ropeCurves: ropes }
  }, [w, h])

  return (
    <group>
      {ropeCurves.map((curve, i) => (
        <mesh key={i}>
          <tubeGeometry args={[curve, 12, 0.0015, 4, false]} />
          <meshStandardMaterial color="#1a1a1a" roughness={0.9} metalness={0} />
        </mesh>
      ))}
    </group>
  )
}

// Climb: board with random grip holds
function ClimbGeometry({ w, h, shape, color, flip }: { w: number; h: number; shape: THREE.Shape; color: string; flip: boolean }) {
  const { board, grips } = useMemo(() => {
    const boardGeo = new THREE.ExtrudeGeometry(shape, { depth: THICKNESS * 2, bevelEnabled: false })
    const seed = (w * 1000 + h * 100) | 0
    const rand = (i: number) => ((Math.sin(seed + i * 127.1) * 43758.5453) % 1 + 1) % 1
    const count = Math.max(2, Math.round(w * h * 22))
    const margin = 0.04
    // Latin hypercube sampling
    const iw = (w - margin * 2) / count
    const ih = (h - margin * 2) / count
    const gripData: { x: number; y: number; geo: THREE.BufferGeometry }[] = []
    const ySlots = Array.from({ length: count }, (_, i) => i)
    // shuffle y slots
    for (let i = ySlots.length - 1; i > 0; i--) {
      const j = Math.floor(rand(i + seed) * (i + 1))
      ;[ySlots[i], ySlots[j]] = [ySlots[j], ySlots[i]]
    }
    for (let i = 0; i < count; i++) {
      const x = margin + (i + rand(i * 3)) * iw
      const y = margin + (ySlots[i] + rand(i * 3 + 1)) * ih
      // organic blob shape using deformed sphere
      const geo = new THREE.SphereGeometry(0.025, 8, 6)
      const pos = geo.attributes.position
      for (let v = 0; v < pos.count; v++) {
        const px = pos.getX(v), py = pos.getY(v), pz = pos.getZ(v)
        const noise = 1 + (rand(i * 100 + v * 7) - 0.5) * 0.5
        const squash = 0.3 + rand(i * 50 + 3) * 0.2
        pos.setXYZ(v, px * (0.8 + rand(i * 100 + v) * 0.4) * noise, py * (0.8 + rand(i * 100 + v + 50) * 0.4) * noise, pz * squash)
      }
      pos.needsUpdate = true
      geo.computeVertexNormals()
      gripData.push({ x, y, geo })
    }
    return { board: boardGeo, grips: gripData }
  }, [w, h, shape])

  const gripColors = ['#e53e3e', '#3182ce', '#38a169', '#ecc94b', '#ed8936']
  const zOff = flip ? -0.008 : THICKNESS * 2 + 0.008

  return (
    <group>
      <mesh geometry={board}>
        <meshStandardMaterial color={color} roughness={0.8} metalness={0.05} side={THREE.DoubleSide} />
      </mesh>
      {grips.map((g, i) => (
        <mesh key={i} geometry={g.geo} position={[g.x, g.y, zOff]}>
          <meshStandardMaterial color={gripColors[i % gripColors.length]} roughness={0.7} metalness={0.05} />
        </mesh>
      ))}
    </group>
  )
}

// Trampoline: a solid cloth in the middle + short lacing lines tying it to the frame.
function TrampolineGeometry({ w, h, color, emissive, emissiveIntensity }: {
  w: number; h: number; color: string; emissive: string; emissiveIntensity: number
}) {
  const border = 0.05 // 5cm gap between cloth and frame, spanned by laces
  const cw = Math.max(0.01, w - border * 2)
  const ch = Math.max(0.01, h - border * 2)

  const laces = useMemo(() => {
    const items: { pos: [number, number, number]; rot: [number, number, number] }[] = []
    const spacing = 0.07
    for (let x = border; x <= w - border + 1e-6; x += spacing) {
      items.push({ pos: [x, border / 2, 0], rot: [0, 0, 0] })          // bottom edge
      items.push({ pos: [x, h - border / 2, 0], rot: [0, 0, 0] })      // top edge
    }
    for (let y = border; y <= h - border + 1e-6; y += spacing) {
      items.push({ pos: [border / 2, y, 0], rot: [0, 0, Math.PI / 2] })       // left edge
      items.push({ pos: [w - border / 2, y, 0], rot: [0, 0, Math.PI / 2] })   // right edge
    }
    return items
  }, [w, h])

  return (
    <group>
      <mesh position={[w / 2, h / 2, 0]}>
        <planeGeometry args={[cw, ch]} />
        <meshStandardMaterial
          color={color} emissive={emissive} emissiveIntensity={emissiveIntensity}
          side={THREE.DoubleSide} metalness={0.1} roughness={0.75}
        />
      </mesh>
      {laces.map((l, i) => (
        <mesh key={i} position={l.pos} rotation={l.rot}>
          <cylinderGeometry args={[0.0018, 0.0018, border, 5]} />
          <meshStandardMaterial color="#1a1a1a" roughness={0.7} metalness={0.3} />
        </mesh>
      ))}
    </group>
  )
}

export default function PanelMesh({ panel }: { panel: Panel }) {
  const { state, dispatch } = useDesign()
  const [hovered, setHovered] = useState(false)
  const isSelected = state.selectedIds.includes(panel.id)
  const isHighlighted = state.highlightedIds.includes(panel.id)
  const mat = panel.material || 'solid'
  const { origin, w, h, quat } = usePanelTransform(panel)

  const shape = useMemo(() => createPanelShape(w, h, NOTCH_RADIUS), [w, h])

  const extrudedGeo = useMemo(() => {
    if (mat === 'net') return null
    const depth = mat === 'climb' ? THICKNESS * 2 : THICKNESS
    return new THREE.ExtrudeGeometry(shape, { depth, bevelEnabled: false })
  }, [shape, mat])

  const rainbowTex = useMemo(() => {
    if (mat !== 'rainbow') return null
    const canvas = document.createElement('canvas')
    canvas.width = 1
    canvas.height = 128
    const ctx = canvas.getContext('2d')!
    const colors = ['#e53e3e', '#ed8936', '#ecc94b', '#38a169', '#3182ce', '#805ad5']
    const bandH = canvas.height / (colors.length * 2) // color + gap alternating
    ctx.clearRect(0, 0, 1, canvas.height)
    colors.forEach((c, i) => { ctx.fillStyle = c; ctx.fillRect(0, i * bandH * 2, 1, bandH) })
    const tex = new THREE.CanvasTexture(canvas)
    tex.wrapS = tex.wrapT = THREE.RepeatWrapping
    tex.repeat.set(1, 2)
    tex.center.set(0.5, 0.5)
    tex.rotation = panel.rainbowVertical ? Math.PI / 2 : 0
    return tex
  }, [mat, panel.rainbowVertical])

  const pointerHandlers = {
    onClick: (e: { stopPropagation: () => void; shiftKey?: boolean; metaKey?: boolean; ctrlKey?: boolean }) => { e.stopPropagation(); dispatch({ type: 'SELECT', id: panel.id, additive: !!(e.shiftKey || e.metaKey || e.ctrlKey) }) },
    onPointerOver: (e: { stopPropagation: () => void }) => { e.stopPropagation(); setHovered(true); document.body.style.cursor = 'pointer' },
    onPointerOut: () => { setHovered(false); document.body.style.cursor = 'auto' },
  }

  const emissive = isSelected ? panel.color : isHighlighted ? '#f59e0b' : hovered ? '#ffffff' : '#000000'
  const emissiveIntensity = isSelected ? 0.3 : isHighlighted ? 0.55 : hovered ? 0.15 : 0

  // Net panel: rope grid + transparent hit area
  if (mat === 'net') {
    const hitGeo = new THREE.PlaneGeometry(w, h)
    hitGeo.translate(w / 2, h / 2, 0)
    return (
      <group position={origin} quaternion={quat} {...pointerHandlers}>
        <mesh geometry={hitGeo}>
          <meshStandardMaterial transparent opacity={0.01} side={THREE.DoubleSide} depthWrite={false} />
        </mesh>
        <NetGeometry w={w} h={h} />
      </group>
    )
  }

  // Climb panel: thick board with bumps
  if (mat === 'climb') {
    return (
      <group position={origin} quaternion={quat} {...pointerHandlers}>
        <ClimbGeometry w={w} h={h} shape={shape} color={panel.color} flip={!!panel.normalFlip} />
      </group>
    )
  }

  // Trampoline: net border ring + solid bouncy center
  if (mat === 'trampoline') {
    return (
      <group position={origin} quaternion={quat} {...pointerHandlers}>
        <TrampolineGeometry
          w={w} h={h}
          color={isSelected ? '#ffffff' : '#1a1a1a'}
          emissive={emissive}
          emissiveIntensity={emissiveIntensity}
        />
      </group>
    )
  }

  if (!extrudedGeo) return null

  const baseColor = isSelected ? '#ffffff' : mat === 'rainbow' ? '#ffffff' : panel.color

  const getMaterialProps = () => {
    switch (mat) {
      case 'glass':
        return { transparent: true, opacity: 0.25, metalness: 0.95, roughness: 0.02, envMapIntensity: 1.5 }
      case 'mirror':
        return { transparent: false, opacity: 1, metalness: 1, roughness: 0.02, envMapIntensity: 3 }
      case 'rainbow':
        return { transparent: true, opacity: 1, metalness: 0.05, roughness: 0.7, alphaTest: 0.1 }
      default:
        return { transparent: false, opacity: 1, metalness: 0.05, roughness: 0.7 }
    }
  }

  return (
    <group position={origin} quaternion={quat}>
      <mesh geometry={extrudedGeo} {...pointerHandlers}>
        <meshStandardMaterial
          color={baseColor}
          map={rainbowTex}
          emissive={emissive}
          emissiveIntensity={emissiveIntensity}
          side={THREE.DoubleSide}
          {...getMaterialProps()}
        />
      </mesh>
      {/* glass edge tint */}
      {mat === 'glass' && (
        <mesh geometry={extrudedGeo}>
          <meshStandardMaterial
            color="#aaddff"
            transparent
            opacity={0.08}
            side={THREE.BackSide}
            depthWrite={false}
          />
        </mesh>
      )}
    </group>
  )
}
