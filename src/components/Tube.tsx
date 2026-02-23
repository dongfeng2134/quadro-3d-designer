import { useRef, useMemo, useState } from 'react'
import * as THREE from 'three'
import { useFrame } from '@react-three/fiber'
import type { Tube as TubeType } from '../utils/types'
import { SCALE, COLOR_HEX, CONNECTOR_SIZE, computeTubeEndpoint } from '../utils/types'
import { useDesign } from '../store/designStore'

const CAP_LEN = CONNECTOR_SIZE * 0.5 * 10 * SCALE // 2.5cm in scene units

export default function TubeMesh({ tube }: { tube: TubeType }) {
  const { state, dispatch } = useDesign()
  const groupRef = useRef<THREE.Group>(null)
  const [hovered, setHovered] = useState(false)
  const [segments, setSegments] = useState(32)
  const isSelected = state.selectedId === tube.id
  const isPanelFirst = state.panelFirstTube === tube.id

  const endPos = computeTubeEndpoint(tube.position, tube.direction, tube.length + CONNECTOR_SIZE)
  const pk = (p: [number, number, number]) => p.map(v => Math.round(v)).join(',')
  const selectedConn = state.design.connectors.find(c => c.id === state.selectedId)
  const connKey = selectedConn ? pk(selectedConn.position) : ''
  const startHighlight = connKey === pk(tube.position)
  const endHighlight = connKey === pk(endPos)

  const { midpoint, euler, sceneLength } = useMemo(() => {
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
    const len = Math.sqrt(dx * dx + dy * dy + dz * dz)
    const dir = new THREE.Vector3(dx, dy, dz).normalize()
    const quat = new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), dir)
    const e = new THREE.Euler().setFromQuaternion(quat)
    return { midpoint: mid, euler: [e.x, e.y, e.z] as [number, number, number], sceneLength: len }
  }, [tube])

  useFrame(({ camera }) => {
    if (!groupRef.current) return
    const dist = camera.position.distanceTo(groupRef.current.position)
    const s = dist < 0.3 ? 32 : dist < 1 ? 24 : dist < 3 ? 16 : 8
    if (s !== segments) setSegments(s)
  })

  const handleClick = (e: { stopPropagation: () => void }) => {
    e.stopPropagation()
    if (state.panelFirstTube) {
      dispatch({ type: 'ADD_PANEL', tubeId: tube.id })
    } else {
      dispatch({ type: 'SELECT', id: tube.id })
    }
  }

  const baseColor = COLOR_HEX[tube.color]
  const radius = 0.025
  const bodyLen = sceneLength - CAP_LEN * 2
  const capOffset = (bodyLen + CAP_LEN) / 2

  const matProps = {
    metalness: 0.3,
    roughness: 0.4,
  }

  return (
    <group
      ref={groupRef}
      position={midpoint}
      rotation={euler}
      onClick={handleClick}
      onPointerOver={e => { e.stopPropagation(); setHovered(true); document.body.style.cursor = 'pointer' }}
      onPointerOut={() => { setHovered(false); document.body.style.cursor = 'auto' }}
    >
      {/* top cap (end side) */}
      <mesh position={[0, capOffset, 0]}>
        <cylinderGeometry args={[radius, radius, CAP_LEN, segments]} />
        <meshStandardMaterial
          color={endHighlight ? '#66bbff' : '#222222'}
          emissive={endHighlight ? '#66bbff' : '#000000'}
          emissiveIntensity={endHighlight ? 0.4 : 0}
          {...matProps}
        />
      </mesh>
      {/* body - colored */}
      <mesh>
        <cylinderGeometry args={[radius, radius, bodyLen, segments]} />
        <meshStandardMaterial
          color={isSelected || isPanelFirst ? '#ffffff' : baseColor}
          emissive={isSelected ? baseColor : isPanelFirst ? '#ffaa00' : hovered ? '#ffffff' : '#000000'}
          emissiveIntensity={isSelected ? 0.5 : isPanelFirst ? 0.6 : hovered ? 0.3 : 0}
          {...matProps}
        />
      </mesh>
      {/* bottom cap (start side) */}
      <mesh position={[0, -capOffset, 0]}>
        <cylinderGeometry args={[radius, radius, CAP_LEN, segments]} />
        <meshStandardMaterial
          color={startHighlight ? '#66bbff' : '#222222'}
          emissive={startHighlight ? '#66bbff' : '#000000'}
          emissiveIntensity={startHighlight ? 0.4 : 0}
          {...matProps}
        />
      </mesh>
    </group>
  )
}
