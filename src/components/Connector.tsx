import { useRef, useState } from 'react'
import * as THREE from 'three'
import { ThreeEvent } from '@react-three/fiber'
import { Html } from '@react-three/drei'
import { Connector as ConnType, SCALE, DIRECTIONS } from '../utils/types'
import { useDesign } from '../store/designStore'

export default function ConnectorMesh({ connector }: { connector: ConnType }) {
  const { state, dispatch } = useDesign()
  const ref = useRef<THREE.Mesh>(null)
  const [showMenu, setShowMenu] = useState(false)
  const isSelected = state.selectedId === connector.id

  const pos: [number, number, number] = [
    connector.position[0] * SCALE,
    connector.position[1] * SCALE,
    connector.position[2] * SCALE,
  ]

  const handleClick = (e: ThreeEvent<MouseEvent>) => {
    e.stopPropagation()
    dispatch({ type: 'SELECT', id: connector.id })
    setShowMenu(prev => !prev)
  }

  const addTube = (dir: readonly [number, number, number]) => {
    dispatch({ type: 'ADD_TUBE', connectorId: connector.id, direction: [...dir] as [number, number, number] })
    setShowMenu(false)
  }

  return (
    <group position={pos}>
      <mesh ref={ref} onClick={handleClick}>
        <sphereGeometry args={[0.018, 12, 12]} />
        <meshStandardMaterial
          color={isSelected ? '#ffffff' : '#888888'}
          emissive={isSelected ? '#4488ff' : '#000000'}
          emissiveIntensity={isSelected ? 0.6 : 0}
          metalness={0.5}
          roughness={0.3}
        />
      </mesh>
      {showMenu && (
        <Html center distanceFactor={1.5} style={{ pointerEvents: 'auto' }}>
          <div
            className="bg-gray-900/95 backdrop-blur rounded-lg p-2 shadow-xl border border-gray-700 min-w-[120px]"
            onClick={e => e.stopPropagation()}
          >
            <div className="text-[10px] text-gray-400 mb-1 text-center font-medium">Add tube</div>
            {DIRECTIONS.map(d => (
              <button
                key={d.label}
                onClick={() => addTube(d.vec)}
                className="block w-full text-left text-xs text-white px-2 py-1 rounded hover:bg-blue-600 transition-colors"
              >
                {d.label}
              </button>
            ))}
          </div>
        </Html>
      )}
    </group>
  )
}
