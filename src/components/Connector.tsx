import { useRef, useState, useEffect } from 'react'
import * as THREE from 'three'
import { useFrame } from '@react-three/fiber'
import type { Connector as ConnType } from '../utils/types'
import { SCALE, COLOR_HEX } from '../utils/types'
import { useDesign } from '../store/designStore'

const ARROW_DIRS: { dir: [number, number, number]; color: string; label: string }[] = [
  { dir: [1, 0, 0], color: '#ef4444', label: '+X' },
  { dir: [-1, 0, 0], color: '#f87171', label: '-X' },
  { dir: [0, 1, 0], color: '#22c55e', label: '+Y' },
  { dir: [0, -1, 0], color: '#86efac', label: '-Y' },
  { dir: [0, 0, 1], color: '#3b82f6', label: '+Z' },
  { dir: [0, 0, -1], color: '#93c5fd', label: '-Z' },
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

export default function ConnectorMesh({ connector }: { connector: ConnType }) {
  const { state, dispatch } = useDesign()
  const [showArrows, setShowArrows] = useState(false)
  const isSelected = state.selectedId === connector.id

  useEffect(() => {
    if (state.selectedId !== connector.id) setShowArrows(false)
  }, [state.selectedId, connector.id])

  const pos: [number, number, number] = [
    connector.position[0] * SCALE,
    connector.position[1] * SCALE,
    connector.position[2] * SCALE,
  ]

  const handleClick = (e: { stopPropagation: () => void }) => {
    e.stopPropagation()
    dispatch({ type: 'SELECT', id: connector.id })
    setShowArrows(prev => !prev)
  }

  const addTube = (dir: [number, number, number]) => {
    dispatch({ type: 'ADD_TUBE', connectorId: connector.id, direction: dir })
    setShowArrows(false)
  }

  const highlightColor = '#66bbff'

  const [hovered, setHovered] = useState(false)
  const [segments, setSegments] = useState(32)
  const groupRef = useRef<THREE.Group>(null)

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
        <sphereGeometry args={[0.025, segments, segments]} />
        <meshStandardMaterial
          color={isSelected ? highlightColor : hovered ? '#555555' : '#222222'}
          emissive={isSelected ? highlightColor : hovered ? '#ffffff' : '#000000'}
          emissiveIntensity={isSelected ? 0.6 : hovered ? 0.4 : 0}
          metalness={0.5}
          roughness={0.3}
        />
      </mesh>
      {showArrows && ARROW_DIRS.map(a => (
        <DirectionArrow
          key={a.label}
          dir={a.dir}
          color={a.color}
          onClick={() => addTube(a.dir)}
        />
      ))}
    </group>
  )
}
