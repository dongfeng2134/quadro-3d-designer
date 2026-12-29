import { useEffect } from 'react'
import Scene from './components/Scene'
import Toolbar from './components/Toolbar'
import PartsList from './components/PartsList'
import LivePreviewBridge from './components/LivePreviewBridge'
import { DesignProvider, useDesign } from './store/designStore'
import { LanguageProvider, useI18n } from './i18n'

function Toast() {
  const { state, dispatch } = useDesign()
  const { t } = useI18n()
  useEffect(() => {
    if (!state.toast) return
    const timer = setTimeout(() => dispatch({ type: 'DISMISS_TOAST' }), 3000)
    return () => clearTimeout(timer)
  }, [state.toast, dispatch])
  if (!state.toast) return null
  return (
    <div className="fixed top-4 left-1/2 -translate-x-1/2 bg-red-800 text-white text-sm px-4 py-2 rounded-lg shadow-lg z-50">
      {t(state.toast)}
    </div>
  )
}

function AppInner() {
  const { state, dispatch } = useDesign()

  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      const target = e.target
      if (
        target instanceof HTMLInputElement
        || target instanceof HTMLTextAreaElement
        || target instanceof HTMLSelectElement
        || (target instanceof HTMLElement && target.isContentEditable)
      ) return
      const modifier = e.ctrlKey || e.metaKey
      const key = e.key.toLowerCase()
      if (modifier && key === 'z') {
        e.preventDefault()
        dispatch({ type: e.shiftKey ? 'REDO' : 'UNDO' })
        return
      }
      if (modifier && key === 'y') {
        e.preventDefault()
        dispatch({ type: 'REDO' })
        return
      }
      if ((e.key === 'Delete' || e.key === 'Backspace') && state.selectedIds.length > 0) {
        dispatch({ type: 'DELETE_SELECTED' })
      }
    }
    window.addEventListener('keydown', handler)
    return () => window.removeEventListener('keydown', handler)
  }, [state.selectedIds, dispatch])

  return (
    <div className="app-viewport w-screen flex flex-col md:flex-row bg-gray-950 overflow-hidden">
      <Toolbar />
      <Scene />
      <PartsList />
      <Toast />
      <LivePreviewBridge />
    </div>
  )
}

export default function App() {
  return (
    <LanguageProvider>
      <DesignProvider>
        <AppInner />
      </DesignProvider>
    </LanguageProvider>
  )
}
