import { useRef, useState, useEffect, useMemo } from 'react'
import * as THREE from 'three'
import { useFrame } from '@react-three/fiber'
import type { Connector as ConnType, Tube as TubeType } from '../utils/types'
import { SCALE, CONNECTOR_SIZE, computeTubeEndpoint, computeCurvedEndpoint, tubeFarConnector } from '../utils/types'
import { useDesign } from '../store/designStore'

const CAP_LEN = CONNECTOR_SIZE * 0.5 * 10 * SCALE // 2.5cm
const RADIUS = 0.025

const ARROW_DIRS: { dir: [number, number, number]; color: string; label: string }[] = [
  { dir: [1, 0, 0], color: '#ef4444', label: '+X' },
  { dir: [-1, 0, 0], color: '#f87171', label: '-X' },
  { dir: [0, 1, 0], color: '#22c55e', label: '+Y' },
  { dir: [0, -1, 0], color: '#86efac', label: '-Y' },
  { dir: [0, 0, 1], color: '#3b82f6', label: '+Z' },
  { dir: [0, 0, -1], color: '#93c5fd', label: '-Z' },
]

const s = Math.SQRT1_2
const DIAG_DIRS: { dir: [number, number, number]; color: string; label: string }[] = [
  { dir: [s, s, 0], color: '#f59e0b', label: '+X+Y' },
  { dir: [s, -s, 0], color: '#d97706', label: '+X-Y' },
  { dir: [-s, s, 0], color: '#fbbf24', label: '-X+Y' },
  { dir: [-s, -s, 0], color: '#b45309', label: '-X-Y' },
  { dir: [0, s, s], color: '#10b981', label: '+Y+Z' },
  { dir: [0, s, -s], color: '#059669', label: '+Y-Z' },
  { dir: [0, -s, s], color: '#34d399', label: '-Y+Z' },
  { dir: [0, -s, -s], color: '#047857', label: '-Y-Z' },
  { dir: [s, 0, s], color: '#6366f1', label: '+X+Z' },
  { dir: [s, 0, -s], color: '#4f46e5', label: '+X-Z' },
  { dir: [-s, 0, s], color: '#818cf8', label: '-X+Z' },
  { dir: [-s, 0, -s], color: '#4338ca', label: '-X-Z' },
]

const ARROW_LENGTH = 0.06
const CONE_LENGTH = 0.03
const CONE_RADIUS = 0.012

function DirectionArrow({ dir, color, onClick }: {
  dir: [number, number, number]
  color: string
  onClick: () => void
}) {
  const [hovered, setHovered] = useState(false)

  const { shaftPos, shaftRot, conePos, coneRot } = (() => {
    const d = new THREE.Vector3(...dir)
    const halfShaft = ARROW_LENGTH / 2
    const shaftP = d.clone().multiplyScalar(halfShaft + 0.03)
    const coneP = d.clone().multiplyScalar(ARROW_LENGTH + 0.03 + CONE_LENGTH / 2)
    const quat = new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), d)
    const euler = new THREE.Euler().setFromQuaternion(quat)
    return {
      shaftPos: shaftP.toArray() as [number, number, number],
      shaftRot: [euler.x, euler.y, euler.z] as [number, number, number],
      conePos: coneP.toArray() as [number, number, number],
      coneRot: [euler.x, euler.y, euler.z] as [number, number, number],
    }
  })()

  const scale = hovered ? 1.4 : 1

  return (
    <group
      onClick={e => { e.stopPropagation(); onClick() }}
      onPointerOver={e => { e.stopPropagation(); setHovered(true); document.body.style.cursor = 'pointer' }}
      onPointerOut={() => { setHovered(false); document.body.style.cursor = 'auto' }}
      scale={[scale, scale, scale]}
    >
      <mesh position={shaftPos} rotation={shaftRot}>
        <cylinderGeometry args={[0.005, 0.005, ARROW_LENGTH, 8]} />
        <meshStandardMaterial color={color} emissive={hovered ? color : '#000'} emissiveIntensity={hovered ? 0.8 : 0} />
      </mesh>
      <mesh position={conePos} rotation={coneRot}>
        <coneGeometry args={[CONE_RADIUS, CONE_LENGTH, 8]} />
        <meshStandardMaterial color={color} emissive={hovered ? color : '#000'} emissiveIntensity={hovered ? 0.8 : 0} />
      </mesh>
    </group>
  )
}

function ConnectorCap({ tube, connPos, segments, highlight, glowColor }: {
  tube: TubeType
  connPos: [number, number, number]
  segments: number
  highlight: boolean
  glowColor: string
}) {
  const { capPos, capRot } = useMemo(() => {
    const end = tube.curved && tube.curveEnd
      ? computeCurvedEndpoint(tube.position, tube.direction, tube.curveEnd, tube.length)
      : computeTubeEndpoint(tube.position, tube.direction, tube.length + CONNECTOR_SIZE)
    const pkf = (p: [number, number, number]) => p.map(v => Math.round(v)).join(',')
    const isStart = pkf(connPos) === pkf(tube.position)

    let dir: THREE.Vector3
    if (tube.curved && tube.curveEnd) {
      // at start: direction is tube.direction (normalized), at end: direction is tube.curveEnd
      const mag = Math.sqrt(tube.direction[0] ** 2 + tube.direction[1] ** 2 + tube.direction[2] ** 2)
      const startDir = new THREE.Vector3(tube.direction[0] / mag, tube.direction[1] / mag, tube.direction[2] / mag)
      const endDir = new THREE.Vector3(...tube.curveEnd)
      dir = isStart ? startDir : endDir
    } else {
      const s = SCALE
      const from = isStart ? tube.position : end
      const to = isStart ? end : tube.position
      const dx = (to[0] - from[0]) * s
      const dy = (to[1] - from[1]) * s
      const dz = (to[2] - from[2]) * s
      const mag = Math.sqrt(dx * dx + dy * dy + dz * dz)
      dir = new THREE.Vector3(dx / mag, dy / mag, dz / mag)
    }

    const pos: [number, number, number] = [dir.x * CAP_LEN * 0.5, dir.y * CAP_LEN * 0.5, dir.z * CAP_LEN * 0.5]
    const quat = new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), dir)
    const euler = new THREE.Euler().setFromQuaternion(quat)
    return { capPos: pos, capRot: [euler.x, euler.y, euler.z] as [number, number, number] }
  }, [tube, connPos])

  return (
    <mesh position={capPos} rotation={capRot} raycast={() => null}>
      <cylinderGeometry args={[RADIUS, RADIUS, CAP_LEN, segments]} />
      <meshStandardMaterial
        color={highlight ? glowColor : '#222222'}
        emissive={highlight ? glowColor : '#000000'}
        emissiveIntensity={highlight ? 0.4 : 0}
        metalness={0.3}
        roughness={0.4}
      />
    </mesh>
  )
}

export default function ConnectorMesh({ connector, connectedTubes }: { connector: ConnType; connectedTubes: TubeType[] }) {
  const { state, dispatch } = useDesign()
  const [showArrows, setShowArrows] = useState(false)
  const [hovered, setHovered] = useState(false)
  const [segments, setSegments] = useState(32)
  const groupRef = useRef<THREE.Group>(null)
  const isSelected = state.selectedIds.includes(connector.id)
  const isHighlighted = state.highlightedIds.includes(connector.id)

  useEffect(() => {
    if (state.selectedId !== connector.id) setShowArrows(false)
  }, [state.selectedId, connector.id])

  const pos: [number, number, number] = [
    connector.position[0] * SCALE,
    connector.position[1] * SCALE,
    connector.position[2] * SCALE,
  ]

  const handleClick = (e: {
    stopPropagation: () => void
    shiftKey?: boolean
    metaKey?: boolean
    ctrlKey?: boolean
  }) => {
    e.stopPropagation()
    const additive = !!(e.shiftKey || e.metaKey || e.ctrlKey)
    dispatch({ type: 'SELECT', id: connector.id, additive })
    setShowArrows(prev => additive ? false : !prev)
  }

  const addTube = (dir: [number, number, number]) => {
    if (state.diagonal) {
      // 45° corner piece: a joint→socket component, normal tubes attach at the socket
      dispatch({ type: 'ADD_CORNER', connectorId: connector.id, direction: dir })
    } else if (state.curved) {
      // auto-pick first perpendicular direction as default curveEnd
      const [, dy] = dir
      const curveEnd: [number, number, number] = Math.abs(dy) > 0.5
        ? [1, 0, 0]  // vertical → bend to +X
        : [0, 1, 0]  // horizontal → bend to +Y
      dispatch({ type: 'ADD_TUBE', connectorId: connector.id, direction: dir, curveEnd })
    } else {
      dispatch({ type: 'ADD_TUBE', connectorId: connector.id, direction: dir })
    }
    setShowArrows(false)
  }

  const highlight = isSelected || hovered || isHighlighted
  const highlightColor = '#66bbff'
  const glowColor = isSelected ? '#66bbff' : isHighlighted ? '#f59e0b' : '#66bbff'

  // A 45° tube can only fold "back" toward the structure: its diagonal must point
  // back along the axis an incoming tube came from. Compute the allowed diagonals.
  const pkc = (p: [number, number, number]) => p.map(v => Math.round(v)).join(',')
  const here = pkc(connector.position)
  const bodyDirs: [number, number, number][] = []
  for (const t of connectedTubes) {
    if (t.curved) continue
    const far = tubeFarConnector(t)
    const other = pkc(t.position) === here ? far : t.position
    const v = new THREE.Vector3(other[0] - connector.position[0], other[1] - connector.position[1], other[2] - connector.position[2])
    if (v.lengthSq() === 0) continue
    v.normalize()
    bodyDirs.push([v.x, v.y, v.z])
  }
  const isFoldBack = (d: [number, number, number]) =>
    bodyDirs.some(b => d[0] * b[0] + d[1] * b[1] + d[2] * b[2] > 0.5)
  const diagDirs = bodyDirs.length > 0 ? DIAG_DIRS.filter(a => isFoldBack(a.dir)) : DIAG_DIRS
  // a 45° corner can only happen once: if a corner already plugs into here, no more adds
  const alreadyBent = (state.design.corners ?? []).some(cn => pkc(cn.jointPos) === here)

  // If something diagonal arrives here (a 45° corner socket, or a diagonal tube),
  // the extend directions should follow that tube: parallel + perpendicular (0°/90°),
  // not the world axes (which sit at 45° to a diagonal).
  const isAxis = (d: [number, number, number]) => d.filter(v => Math.abs(v) > 1e-6).length === 1
  let refDir: [number, number, number] | null = null
  for (const cn of state.design.corners ?? []) {
    if (pkc(cn.socketPos) === here && !isAxis(cn.dir)) { refDir = cn.dir; break }
  }
  if (!refDir) {
    for (const t of connectedTubes) {
      if (t.curved) continue
      const far = tubeFarConnector(t)
      if (pkc(far) === here) {
        const v = new THREE.Vector3(far[0] - t.position[0], far[1] - t.position[1], far[2] - t.position[2])
        if (v.lengthSq() > 0) {
          v.normalize()
          if (!isAxis([v.x, v.y, v.z])) { refDir = [v.x, v.y, v.z]; break }
        }
      }
    }
  }

  // extend directions: world axes by default, or a tube-aligned local frame when diagonal
  type ArrowDir = { dir: [number, number, number]; color: string; label: string }
  let extendDirs: ArrowDir[] = ARROW_DIRS
  if (refDir) {
    const r = new THREE.Vector3(...refDir).normalize()
    const ax = Math.abs(r.x) <= Math.abs(r.y) && Math.abs(r.x) <= Math.abs(r.z)
      ? new THREE.Vector3(1, 0, 0)
      : Math.abs(r.y) <= Math.abs(r.z) ? new THREE.Vector3(0, 1, 0) : new THREE.Vector3(0, 0, 1)
    const u = new THREE.Vector3().crossVectors(r, ax).normalize()
    const w = new THREE.Vector3().crossVectors(r, u).normalize()
    const tup = (v: THREE.Vector3): [number, number, number] => [v.x, v.y, v.z]
    extendDirs = [
      { dir: tup(r), color: '#ffffff', label: 'fwd' },          // continue straight (parallel)
      { dir: tup(u), color: '#88aaff', label: '+u' },           // 90°
      { dir: tup(u.clone().negate()), color: '#88aaff', label: '-u' },
      { dir: tup(w), color: '#88aaff', label: '+w' },
      { dir: tup(w.clone().negate()), color: '#88aaff', label: '-w' },
      // backward (into the incoming tube) intentionally omitted → 5 directions
    ]
  }

  useFrame(({ camera }) => {
    if (!groupRef.current) return
    const dist = camera.position.distanceTo(groupRef.current.position)
    const s = dist < 0.3 ? 32 : dist < 1 ? 24 : dist < 3 ? 16 : 8
    if (s !== segments) setSegments(s)
  })

  return (
    <group position={pos} ref={groupRef}>
      <mesh
        onClick={handleClick}
        onPointerOver={e => { e.stopPropagation(); setHovered(true); document.body.style.cursor = 'pointer' }}
        onPointerOut={() => { setHovered(false); document.body.style.cursor = 'auto' }}
      >
        <sphereGeometry args={[RADIUS, segments, segments]} />
        <meshStandardMaterial
          color={isSelected ? highlightColor : isHighlighted ? '#f59e0b' : hovered ? '#555555' : '#222222'}
          emissive={isSelected ? highlightColor : isHighlighted ? '#f59e0b' : hovered ? '#ffffff' : '#000000'}
          emissiveIntensity={isSelected ? 0.6 : isHighlighted ? 0.75 : hovered ? 0.4 : 0}
          metalness={0.5}
          roughness={0.3}
        />
      </mesh>
      {connectedTubes.map(t => (
        <ConnectorCap key={t.id} tube={t} connPos={connector.position} segments={segments} highlight={highlight} glowColor={glowColor} />
      ))}
      {showArrows && !alreadyBent && (state.diagonal ? diagDirs : extendDirs).map(a => (
        <DirectionArrow key={a.label} dir={a.dir} color={a.color} onClick={() => addTube(a.dir)} />
      ))}
    </group>
  )
}
