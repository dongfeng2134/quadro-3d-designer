import { useEffect } from 'react'
import Scene from './components/Scene'
import Toolbar from './components/Toolbar'
import PartsList from './components/PartsList'
import { DesignProvider, useDesign } from './store/designStore'

function AppInner() {
  const { state, dispatch } = useDesign()

  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if ((e.key === 'Delete' || e.key === 'Backspace') && state.selectedId) {
        dispatch({ type: 'DELETE_SELECTED' })
      }
    }
    window.addEventListener('keydown', handler)
    return () => window.removeEventListener('keydown', handler)
  }, [state.selectedId, dispatch])

  return (
    <div className="h-screen w-screen flex bg-gray-950 overflow-hidden">
      <Toolbar />
      <Scene />
      <PartsList />
    </div>
  )
}

export default function App() {
  return (
    <DesignProvider>
      <AppInner />
    </DesignProvider>
  )
}
