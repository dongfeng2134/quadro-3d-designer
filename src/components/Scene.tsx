import { Canvas } from '@react-three/fiber'
import { OrbitControls, Grid } from '@react-three/drei'
import TubeMesh from './Tube'
import ConnectorMesh from './Connector'
import RoomBoundary from './RoomBoundary'
import { useDesign } from '../store/designStore'

export default function Scene() {
  const { state, dispatch } = useDesign()

  return (
    <Canvas
      camera={{ position: [2, 1.5, 2], fov: 50 }}
      className="flex-1"
      onPointerMissed={() => dispatch({ type: 'SELECT', id: null })}
    >
      <color attach="background" args={['#1a1a2e']} />
      <ambientLight intensity={0.6} />
      <directionalLight position={[5, 8, 5]} intensity={1} />
      <directionalLight position={[-3, 4, -3]} intensity={0.4} />

      <Grid
        args={[10, 10]}
        cellSize={0.035}
        cellThickness={0.5}
        cellColor="#334155"
        sectionSize={0.35}
        sectionThickness={1}
        sectionColor="#475569"
        fadeDistance={8}
        infiniteGrid
      />

      {state.design.tubes.map(t => <TubeMesh key={t.id} tube={t} />)}
      {state.design.connectors.map(c => <ConnectorMesh key={c.id} connector={c} />)}

      <RoomBoundary />
      <OrbitControls makeDefault enableDamping dampingFactor={0.1} />
    </Canvas>
  )
}
