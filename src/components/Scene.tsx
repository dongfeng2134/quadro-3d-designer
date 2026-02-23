import { useRef, useCallback, useMemo } from 'react'
import * as THREE from 'three'
import { Canvas } from '@react-three/fiber'
import { OrbitControls, Grid, GizmoHelper, GizmoViewport } from '@react-three/drei'
import TubeMesh from './Tube'
import ConnectorMesh from './Connector'
import DeleteButton from './DeleteButton'
import PanelMesh from './Panel'
import { useDesign } from '../store/designStore'
import { SCALE, CONNECTOR_SIZE, computeTubeEndpoint } from '../utils/types'

function Controls({ controlsRef }: { controlsRef: React.RefObject<any> }) {
  return <OrbitControls ref={controlsRef} makeDefault enableDamping dampingFactor={0.1} />
}

export default function Scene() {
  const { state, dispatch } = useDesign()
  const canvasRef = useRef<HTMLDivElement>(null)
  const controlsRef = useRef<any>(null)

  const selectedPos = useMemo(() => {
    if (!state.selectedId) return null
    const tube = state.design.tubes.find(t => t.id === state.selectedId)
    if (tube) {
      const end = computeTubeEndpoint(tube.position, tube.direction, tube.length + CONNECTOR_SIZE)
      return new THREE.Vector3(
        (tube.position[0] + end[0]) * 0.5 * SCALE,
        (tube.position[1] + end[1]) * 0.5 * SCALE,
        (tube.position[2] + end[2]) * 0.5 * SCALE,
      )
    }
    const conn = state.design.connectors.find(c => c.id === state.selectedId)
    if (conn) {
      return new THREE.Vector3(conn.position[0] * SCALE, conn.position[1] * SCALE, conn.position[2] * SCALE)
    }
    const panel = state.design.panels.find(p => p.id === state.selectedId)
    if (panel) {
      const c = panel.corners
      return new THREE.Vector3(
        (c[0][0] + c[1][0] + c[2][0] + c[3][0]) * 0.25 * SCALE,
        (c[0][1] + c[1][1] + c[2][1] + c[3][1]) * 0.25 * SCALE,
        (c[0][2] + c[1][2] + c[2][2] + c[3][2]) * 0.25 * SCALE,
      )
    }
    return null
  }, [state.selectedId, state.design])

  const handleSetPivot = useCallback(() => {
    if (controlsRef.current && selectedPos) {
      controlsRef.current.target.copy(selectedPos)
      controlsRef.current.update()
    }
  }, [selectedPos])

  const handleZoom = (factor: number) => {
    const canvas = canvasRef.current?.querySelector('canvas')
    if (canvas) {
      canvas.dispatchEvent(new WheelEvent('wheel', { deltaY: factor, bubbles: true }))
    }
  }

  return (
    <div className="flex-1 relative" ref={canvasRef}>
      <Canvas
        camera={{ position: [2, 1.5, 2], fov: 50 }}
        onPointerMissed={() => dispatch({ type: 'SELECT', id: null })}
      >
        <color attach="background" args={['#e8e8ec']} />
        <ambientLight intensity={0.6} />
        <directionalLight position={[5, 8, 5]} intensity={1} />
        <directionalLight position={[-3, 4, -3]} intensity={0.4} />

        <Grid
          args={[10, 10]}
          cellSize={0.04}
          cellThickness={0.5}
          cellColor="#c0c0c8"
          sectionSize={0.2}
          sectionThickness={1}
          sectionColor="#a0a0b0"
          fadeDistance={8}
          infiniteGrid
        />

        {state.design.tubes.map(t => <TubeMesh key={t.id} tube={t} />)}
        {state.design.connectors.map(c => <ConnectorMesh key={c.id} connector={c} />)}
        {state.design.panels.map(p => <PanelMesh key={p.id} panel={p} />)}

        <DeleteButton />
        <Controls controlsRef={controlsRef} />

        <GizmoHelper alignment="bottom-left" margin={[60, 60]}>
          <GizmoViewport axisColors={['#ef4444', '#22c55e', '#3b82f6']} labelColor="white" />
        </GizmoHelper>
      </Canvas>

      <div className="absolute bottom-4 right-4 flex flex-col gap-1">
        <button
          onClick={() => handleZoom(-200)}
          className="w-9 h-9 bg-gray-800/80 hover:bg-gray-700 text-white rounded-lg text-lg flex items-center justify-center backdrop-blur cursor-pointer transition-colors"
        >
          +
        </button>
        <button
          onClick={() => handleZoom(200)}
          className="w-9 h-9 bg-gray-800/80 hover:bg-gray-700 text-white rounded-lg text-lg flex items-center justify-center backdrop-blur cursor-pointer transition-colors"
        >
          −
        </button>
      </div>

      {state.selectedId && (
        <div className="absolute bottom-4 right-16">
          <button
            onClick={handleSetPivot}
            className="h-9 px-3 bg-gray-800/80 hover:bg-gray-700 text-white rounded-lg text-xs flex items-center justify-center backdrop-blur cursor-pointer transition-colors"
          >
            Set as Pivot
          </button>
        </div>
      )}
    </div>
  )
}
