import { useRef, useMemo } from 'react'
import * as THREE from 'three'
import { ThreeEvent } from '@react-three/fiber'
import { Tube as TubeType, SCALE, COLOR_HEX, computeTubeEndpoint } from '../utils/types'
import { useDesign } from '../store/designStore'

export default function TubeMesh({ tube }: { tube: TubeType }) {
  const { state, dispatch } = useDesign()
  const ref = useRef<THREE.Mesh>(null)
  const isSelected = state.selectedId === tube.id

  const { midpoint, euler, sceneLength } = useMemo(() => {
    const start = tube.position
    const end = computeTubeEndpoint(start, tube.direction, tube.length)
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

  const handleClick = (e: ThreeEvent<MouseEvent>) => {
    e.stopPropagation()
    dispatch({ type: 'SELECT', id: tube.id })
  }

  const radius = 0.012

  return (
    <mesh ref={ref} position={midpoint} rotation={euler} onClick={handleClick}>
      <cylinderGeometry args={[radius, radius, sceneLength, 12]} />
      <meshStandardMaterial
        color={isSelected ? '#ffffff' : COLOR_HEX[tube.color]}
        emissive={isSelected ? COLOR_HEX[tube.color] : '#000000'}
        emissiveIntensity={isSelected ? 0.5 : 0}
        metalness={0.3}
        roughness={0.4}
      />
    </mesh>
  )
}
