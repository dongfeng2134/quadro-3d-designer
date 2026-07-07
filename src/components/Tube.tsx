import { useRef, useMemo, useState } from 'react'
import * as THREE from 'three'
import { useFrame } from '@react-three/fiber'
import type { Tube as TubeType } from '../utils/types'
import { SCALE, COLOR_HEX, CONNECTOR_SIZE, computeTubeEndpoint } from '../utils/types'
import { useDesign } from '../store/designStore'

const CAP_LEN = CONNECTOR_SIZE * 0.5 * 10 * SCALE

export default function TubeMesh({ tube }: { tube: TubeType }) {
  const { state, dispatch } = useDesign()
  const groupRef = useRef<THREE.Group>(null)
  const [hovered, setHovered] = useState(false)
  const [segments, setSegments] = useState(32)
  const isSelected = state.selectedIds.includes(tube.id)
  const isHighlighted = state.highlightedIds.includes(tube.id)
  const isPanelFirst = state.panelFirstTube === tube.id
  const isSlideFirst = state.slideFirstTube === tube.id || state.bridgeFirstTube === tube.id

  const straight = useMemo(() => {
    if (tube.curved) return null
    const start = tube.position
    const end = computeTubeEndpoint(start, tube.direction, tube.length + CONNECTOR_SIZE)
    const s = SCALE
    const mid: [number, number, number] = [
      (start[0] + end[0]) * 0.5 * s,
      (start[1] + end[1]) * 0.5 * s,
      (start[2] + end[2]) * 0.5 * s,
    ]
    const dx = (end[0] - start[0]) * s
    const dy = (end[1] - start[1]) * s
    const dz = (end[2] - start[2]) * s
    const totalLen = Math.sqrt(dx * dx + dy * dy + dz * dz)
    const dir = new THREE.Vector3(dx, dy, dz).normalize()
    const quat = new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), dir)
    const e = new THREE.Euler().setFromQuaternion(quat)
    return { midpoint: mid, euler: [e.x, e.y, e.z] as [number, number, number], bodyLen: totalLen - CAP_LEN * 2 }
  }, [tube])

  const curvedGeo = useMemo(() => {
    if (!tube.curved || !tube.curveEnd) return null
    const s = SCALE
    const pos = new THREE.Vector3(...tube.position).multiplyScalar(s)
    const mag = Math.sqrt(tube.direction[0] ** 2 + tube.direction[1] ** 2 + tube.direction[2] ** 2)
    const startDir = new THREE.Vector3(tube.direction[0] / mag, tube.direction[1] / mag, tube.direction[2] / mag)
    const endDir = new THREE.Vector3(...tube.curveEnd)
    const r = (tube.length + CONNECTOR_SIZE) * 10 * s
    // arc center = pos + r * endDir
    const center = pos.clone().addScaledVector(endDir, r)
    // generate arc points from pos to endpoint, trimming caps
    const totalAngle = Math.PI * 0.5
    const capAngle = (CAP_LEN / r) * (totalAngle / (Math.PI * 0.5))
    const pts: THREE.Vector3[] = []
    const steps = 24
    for (let i = 0; i <= steps; i++) {
      const t = capAngle + (i / steps) * (totalAngle - 2 * capAngle)
      // point on arc: center + r * (-endDir * cos(t) + startDir * sin(t))
      // at t=0: center - r*endDir = pos (start)
      // at t=pi/2: center + r*startDir (end, but going in endDir direction)
      // Wait, let me reconsider. Arc from startDir to endDir:
      // p(t) = pos + r*(endDir*(1-cos(t)) + startDir*sin(t)) ... no
      // center = pos + r*endDir
      // p(t) = center + r*(-endDir*cos(t) + startDir*sin(t))
      // p(0) = center - r*endDir = pos ✓
      // p(pi/2) = center + r*startDir = pos + r*endDir + r*startDir ✓
      pts.push(
        center.clone()
          .addScaledVector(endDir, -r * Math.cos(t))
          .addScaledVector(startDir, r * Math.sin(t))
      )
    }
    const curve = new THREE.CatmullRomCurve3(pts)
    return new THREE.TubeGeometry(curve, steps, 0.025, segments, false)
  }, [tube, segments])

  useFrame(({ camera }) => {
    if (!groupRef.current) return
    const dist = camera.position.distanceTo(groupRef.current.position)
    const s = dist < 0.3 ? 32 : dist < 1 ? 24 : dist < 3 ? 16 : 8
    if (s !== segments) setSegments(s)
  })

  const handleClick = (e: { stopPropagation: () => void; shiftKey?: boolean; metaKey?: boolean; ctrlKey?: boolean }) => {
    e.stopPropagation()
    if (state.panelFirstTube) {
      dispatch({ type: 'ADD_PANEL', tubeId: tube.id })
    } else if (state.slideFirstTube) {
      dispatch({ type: 'ADD_SLIDE', tubeId: tube.id })
    } else if (state.bridgeFirstTube) {
      dispatch({ type: 'ADD_BRIDGE', tubeId: tube.id })
    } else {
      dispatch({ type: 'SELECT', id: tube.id, additive: !!(e.shiftKey || e.metaKey || e.ctrlKey) })
    }
  }

  const baseColor = COLOR_HEX[tube.color]
  const matProps = {
    color: isSelected || isPanelFirst || isSlideFirst ? '#ffffff' : isHighlighted ? '#f59e0b' : baseColor,
    emissive: isSelected ? baseColor : isPanelFirst ? '#ffaa00' : isSlideFirst ? '#00ccaa' : isHighlighted ? '#f59e0b' : hovered ? '#ffffff' : '#000000',
    emissiveIntensity: isSelected ? 0.5 : isPanelFirst || isSlideFirst ? 0.6 : isHighlighted ? 0.7 : hovered ? 0.3 : 0,
    metalness: 0.3,
    roughness: 0.4,
  }

  const pointerHandlers = {
    onClick: handleClick,
    onPointerOver: (e: { stopPropagation: () => void }) => { e.stopPropagation(); setHovered(true); document.body.style.cursor = 'pointer' },
    onPointerOut: () => { setHovered(false); document.body.style.cursor = 'auto' },
  }

  if (tube.curved && curvedGeo) {
    return (
      <group ref={groupRef}>
        <mesh geometry={curvedGeo} {...pointerHandlers}>
          <meshStandardMaterial {...matProps} />
        </mesh>
      </group>
    )
  }

  if (!straight) return null

  return (
    <group ref={groupRef} position={straight.midpoint} rotation={straight.euler} {...pointerHandlers}>
      <mesh>
        <cylinderGeometry args={[0.025, 0.025, straight.bodyLen, segments]} />
        <meshStandardMaterial {...matProps} />
      </mesh>
    </group>
  )
}
