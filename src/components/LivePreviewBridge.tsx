import { useEffect, useRef, useState } from 'react'
import type { Design } from '../utils/types'
import { useDesign } from '../store/designStore'
import { useI18n } from '../i18n'

interface PreviewSnapshot {
  active: boolean
  file: string
  revision: number
  updatedAt: number
  design: Design | null
  error: string | null
}

interface PreviewStatus {
  file: string
  revision: number
  connected: boolean
  error: string | null
}

export default function LivePreviewBridge() {
  const { dispatch, preview } = useDesign()
  const { t } = useI18n()
  const lastRevision = useRef(-1)
  const [status, setStatus] = useState<PreviewStatus>({
    file: '',
    revision: -1,
    connected: false,
    error: null,
  })

  useEffect(() => {
    if (!preview) return
    const source = new EventSource('/__quadro-preview/events')
    source.onopen = () => {
      setStatus(current => ({ ...current, connected: true }))
    }
    source.onmessage = event => {
      try {
        const snapshot = JSON.parse(event.data) as PreviewSnapshot
        if (snapshot.design && snapshot.revision !== lastRevision.current) {
          lastRevision.current = snapshot.revision
          dispatch({ type: 'LOAD_PREVIEW', design: snapshot.design })
        }
        setStatus({
          file: snapshot.file,
          revision: snapshot.revision,
          connected: true,
          error: snapshot.error,
        })
      } catch (error) {
        setStatus(current => ({
          ...current,
          error: error instanceof Error ? error.message : String(error),
        }))
      }
    }
    source.onerror = () => {
      setStatus(current => ({ ...current, connected: false }))
    }
    return () => source.close()
  }, [dispatch, preview])

  if (!preview) return null

  const filename = status.file ? status.file.split(/[\\/]/).pop() : null
  const problem = !!status.error
  const disconnected = status.revision >= 0 && !status.connected
  return (
    <div
      role="status"
      className={`fixed right-3 top-3 z-40 max-w-sm rounded-lg border px-3 py-2 text-xs shadow-lg backdrop-blur ${
        problem
          ? 'border-red-500/50 bg-red-950/90 text-red-100'
          : disconnected
            ? 'border-amber-500/50 bg-amber-950/90 text-amber-100'
            : 'border-sky-500/40 bg-slate-900/90 text-sky-100'
      }`}
    >
      <div className="font-semibold">{t('preview.readOnly')}</div>
      <div className="mt-0.5 truncate text-[11px] opacity-90" title={status.file}>
        {filename ? `${filename} · #${status.revision}` : t('preview.connecting')}
      </div>
      {disconnected && (
        <div className="mt-1 text-[11px]">{t('preview.reconnecting')}</div>
      )}
      {status.error && (
        <div className="mt-1 break-words text-[11px]">
          {t('preview.fileError', { err: status.error })}
        </div>
      )}
    </div>
  )
}
