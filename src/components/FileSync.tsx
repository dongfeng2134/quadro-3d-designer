import { useRef, useState, useEffect, useCallback } from 'react'
import type { Design } from '../utils/types'
import { useDesign } from '../store/designStore'
import { useI18n } from '../i18n'

// Minimal typing for the File System Access API (not in default DOM lib everywhere).
interface FileSystemWritableStream {
  write(data: string): Promise<void>
  close(): Promise<void>
}
interface FSFileHandle {
  name: string
  createWritable(): Promise<FileSystemWritableStream>
  getFile(): Promise<File>
  queryPermission?(opts: { mode: string }): Promise<PermissionState>
  requestPermission?(opts: { mode: string }): Promise<PermissionState>
}
type PickerWindow = Window & {
  showSaveFilePicker?: (opts: unknown) => Promise<FSFileHandle>
  showOpenFilePicker?: (opts: unknown) => Promise<FSFileHandle[]>
}

const supported = typeof window !== 'undefined' && 'showSaveFilePicker' in window

const PICKER_OPTS = {
  suggestedName: 'design.json',
  types: [{ description: 'QUADRO design', accept: { 'application/json': ['.json'] } }],
}

/**
 * Links the design to a file on disk and auto-writes on every change.
 * Uses the File System Access API (Chromium + secure context only).
 */
export default function FileSync() {
  const { state, dispatch } = useDesign()
  const { t } = useI18n()
  const handleRef = useRef<FSFileHandle | null>(null)
  const timerRef = useRef<ReturnType<typeof setTimeout> | null>(null)
  const [fileName, setFileName] = useState<string | null>(null)
  const [status, setStatus] = useState<'idle' | 'saving' | 'saved' | 'error'>('idle')

  const writeNow = useCallback(async (design: Design) => {
    const handle = handleRef.current
    if (!handle) return
    try {
      setStatus('saving')
      const writable = await handle.createWritable()
      await writable.write(JSON.stringify(design, null, 2))
      await writable.close()
      setStatus('saved')
    } catch {
      setStatus('error')
    }
  }, [])

  // debounce writes on design changes
  useEffect(() => {
    if (!handleRef.current) return
    if (timerRef.current) clearTimeout(timerRef.current)
    timerRef.current = setTimeout(() => writeNow(state.design), 600)
    return () => { if (timerRef.current) clearTimeout(timerRef.current) }
  }, [state.design, writeNow])

  if (!supported) {
    return (
      <div>
        <div className="text-[10px] uppercase tracking-wider text-gray-500 mb-1.5">{t('section.autosave')}</div>
        <div className="text-[10px] text-gray-600 leading-snug">
          {t('fs.unavailable')}
        </div>
      </div>
    )
  }

  const linkSave = async () => {
    try {
      const w = window as PickerWindow
      const handle = await w.showSaveFilePicker!(PICKER_OPTS)
      handleRef.current = handle
      setFileName(handle.name)
      await writeNow(state.design)
      dispatch({ type: 'SET_TOAST', message: t('toast.autoSaving', { name: handle.name }) })
    } catch { /* user cancelled */ }
  }

  const linkOpen = async () => {
    try {
      const w = window as PickerWindow
      const [handle] = await w.showOpenFilePicker!({ types: PICKER_OPTS.types })
      const file = await handle.getFile()
      const text = await file.text()
      dispatch({ type: 'SET_DESIGN', design: JSON.parse(text) })
      handleRef.current = handle
      setFileName(handle.name)
      dispatch({ type: 'SET_TOAST', message: t('toast.openedAutoSaving', { name: handle.name }) })
    } catch { /* cancelled or parse error */ }
  }

  const statusLabel = status === 'saving' ? t('fs.saving') : status === 'saved' ? t('fs.saved') : status === 'error' ? t('fs.error') : ''
  const statusColor = status === 'error' ? 'text-red-400' : status === 'saved' ? 'text-green-400' : 'text-gray-500'

  return (
    <div>
      <div className="text-[10px] uppercase tracking-wider text-gray-500 mb-1.5">{t('section.autosave')}</div>
      <div className="flex flex-col gap-1">
        {!fileName ? (
          <>
            <button onClick={linkSave} className="text-xs bg-blue-800 hover:bg-blue-700 text-white py-1.5 px-3 rounded transition-colors cursor-pointer text-left">
              {t('fs.newFile')}
            </button>
            <button onClick={linkOpen} className="text-xs bg-gray-800 hover:bg-gray-700 text-gray-300 py-1.5 px-3 rounded transition-colors cursor-pointer text-left">
              {t('fs.openFile')}
            </button>
          </>
        ) : (
          <div className="flex items-center gap-2 text-xs px-1">
            <span className="text-gray-300 truncate flex-1" title={fileName}>{fileName}</span>
            <span className={statusColor}>{statusLabel}</span>
          </div>
        )}
      </div>
    </div>
  )
}
