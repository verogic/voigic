import { Alert, Badge, Button, Spinner, StatusBar, Tabs, TabsContent, TabsList, TabsTrigger, Toaster } from '@verogic/react'
import { useCallback, useEffect, useRef, useState, type JSX } from 'react'
import { toast } from 'sonner'

import { callCore, onFilesDropped, onLaunchFiles, onMenuCommand, setWindowTitle, takeLaunchFiles, type EngineInfo, type MenuCommand, type RuntimeReport } from '../../integrations/tauri-core'
import { NarrationView, useNarration } from '../narration'
import { SettingsDialog } from '../settings'
import { SetupWizard } from '../setup'
import { isRecipeFile, useVoiceDesigner, VoiceDesigner, type DesignerNotice } from '../voice-designer'
import { APP_SHELL_CONTENT as CONTENT } from './app-shell.content'
import { menuShortcut } from './menu-shortcut.algorithm'

/** Where the speech engine is. */
type EngineState =
  | { kind: 'loading' } |
  { kind: 'ready', info: EngineInfo } |
  { kind: 'missing', parts: string[] } |
  { kind: 'error', message: string }

/**
 * The voigic window: the first-start wizard when parts are missing, else the voice designer or the
 * narration, with the status bar and the toasts. It answers the native menu and its shortcuts.
 *
 * @returns The app.
 */
export function VoigicApp (): JSX.Element {
  const [view, setView] = useState<'loading' | 'setup' | 'designer' | 'narration'>('loading')
  const [engine, setEngine] = useState<EngineState>({ kind: 'loading' })
  const [settingsOpen, setSettingsOpen] = useState(false)

  const notify = useCallback((notice: DesignerNotice) => {
    if (notice.tone === 'success') toast.success(notice.title, { description: notice.detail })
    else toast.error(notice.title, { description: notice.detail })
  }, [])

  const info = engine.kind === 'ready' ? engine.info : null
  const designer = useVoiceDesigner(info, notify)
  const narration = useNarration(designer.recipe, notify)

  useEffect(() => {
    void setWindowTitle(CONTENT.windowTitle(designer.voice.name, designer.dirty))
  }, [designer.voice.name, designer.dirty])

  const startEngine = useCallback(async () => {
    setEngine({ kind: 'loading' })
    try {
      const report = await callCore<RuntimeReport>('runtime_report')
      if (!report.ready) {
        setEngine({ kind: 'missing', parts: report.missing })

        return false
      }
      setEngine({ kind: 'ready', info: await callCore<EngineInfo>('engine_info') })

      return true
    } catch (error) {
      setEngine({ kind: 'error', message: String(error) })

      return true
    }
  }, [])

  const actionsRef = useRef<{ command: (id: MenuCommand) => void, drop: (path: string) => void, dropScript: (path: string) => void }>({ command: () => {}, drop: () => {}, dropScript: () => {} })
  actionsRef.current = {
    command: (id) => {
      const actions: Record<MenuCommand, () => void> = {
        'new-voice': () => {
          designer.newVoice()
          setView('designer')
        },
        'open-recipe': () => {
          void designer.open()
          setView('designer')
        },
        'save-recipe':    () => { void designer.save(false) },
        'save-recipe-as': () => { void designer.save(true) },
        'open-settings':  () => { setSettingsOpen(true) },
        'check-computer': () => { setView('setup') },
        'show-designer':  () => { setView('designer') },
        'show-narration': () => { setView('narration') },
      }
      actions[id]()
    },
    drop: (path) => {
      void designer.open(path)
      setView('designer')
    },
    dropScript: (path) => {
      void narration.openScript(path)
      setView('narration')
    },
  }

  // A recipe that the system asked voigic to open waits until the engine is ready.
  const openLaunchFiles = useCallback(async () => {
    const files = await takeLaunchFiles()
    const recipe = files.at(-1)
    if (recipe !== undefined) actionsRef.current.drop(recipe)
  }, [])

  useEffect(() => {
    void startEngine().then((ready) => {
      setView(ready ? 'designer' : 'setup')
      if (ready) void openLaunchFiles()
    })
  }, [startEngine, openLaunchFiles])

  useEffect(() => {
    const onKey = (event: KeyboardEvent): void => {
      const id = menuShortcut(event)
      if (id === null) return
      event.preventDefault()
      actionsRef.current.command(id)
    }
    addEventListener('keydown', onKey)
    const stopMenu = onMenuCommand((id) => { actionsRef.current.command(id) })
    const stopLaunch = onLaunchFiles((paths) => {
      const recipe = paths.at(-1)
      if (recipe !== undefined) actionsRef.current.drop(recipe)
    })
    const stopDrop = onFilesDropped((paths) => {
      const recipe = paths.find(isRecipeFile)
      const script = paths.find((path) => /\.(?:txt|md|markdown)$/i.test(path))
      if (recipe !== undefined) actionsRef.current.drop(recipe)
      else if (script !== undefined) actionsRef.current.dropScript(script)
    })

    return () => {
      removeEventListener('keydown', onKey)
      void stopMenu.then((unlisten) => { unlisten() })
      void stopDrop.then((unlisten) => { unlisten() })
      void stopLaunch.then((unlisten) => { unlisten() })
    }
  }, [])

  const leaveSetup = (): void => {
    setView('designer')
    void startEngine().then(openLaunchFiles)
  }

  return (
    <div className='flex h-screen flex-col bg-background text-foreground'>
      <main className='flex min-h-0 flex-1 flex-col'>
        {view === 'loading' && (
          <div className='flex h-full items-center justify-center gap-3'>
            <Spinner label={CONTENT.loading} />
          </div>
        )}
        {view === 'setup' && <SetupWizard onDone={leaveSetup} />}
        {(view === 'designer' || view === 'narration') && (
          <Tabs value={view} onValueChange={(value) => { setView(value as 'designer' | 'narration') }} className='min-h-0 flex-1'>
            <TabsList variant='outline' aria-label={CONTENT.viewLabel} className='px-3 pt-2'>
              <TabsTrigger value='designer'>{CONTENT.designerTitle}</TabsTrigger>
              <TabsTrigger value='narration'>{CONTENT.narrationTitle}</TabsTrigger>
            </TabsList>
            <TabsContent value='designer' className='min-h-0 border-t border-border' bodyClassName='flex h-full flex-col'>
              {engine.kind === 'missing' && (
                <Alert tone='warning' title={CONTENT.missingTitle} className='m-3'>
                  <div className='flex items-center gap-3'>
                    <span>{CONTENT.missingText(engine.parts.join(', '))}</span>
                    <Button size='sm' variant='outline' onClick={() => { setView('setup') }}>{CONTENT.checkComputer}</Button>
                  </div>
                </Alert>
              )}
              <div className='min-h-0 flex-1'>
                <VoiceDesigner designer={designer} engine={info} />
              </div>
            </TabsContent>
            <TabsContent value='narration' className='min-h-0 border-t border-border' bodyClassName='h-full'>
              <NarrationView narration={narration} engine={info} voiceName={designer.recipe === null ? null : designer.voice.name} />
            </TabsContent>
          </Tabs>
        )}
      </main>
      <StatusBar
        start={<EngineBadge engine={engine} />}
        end={designer.lastFirstMs === null ? null : <span>{CONTENT.firstSound(designer.lastFirstMs)}</span>}
      />
      <SettingsDialog
        open={settingsOpen}
        onOpenChange={setSettingsOpen}
        engineStatus={<EngineBadge engine={engine} />}
        onCheckComputer={() => { setView('setup') }}
      />
      <Toaster />
    </div>
  )
}

/**
 * The engine state in the status bar, as a dot and words.
 *
 * @param props - The engine state.
 * @param props.engine - The engine state.
 * @returns The badge.
 */
function EngineBadge ({ engine }: { engine: EngineState }): JSX.Element {
  switch (engine.kind) {
    case 'loading': { return <span className='flex items-center gap-2'><Spinner className='size-3' />{CONTENT.engineLoading}</span>
    }
    case 'ready': { return <Badge variant='success' dot>{CONTENT.engineReady(engine.info.version)}</Badge>
    }
    case 'missing': { return <Badge variant='warning' dot>{CONTENT.engineMissing}</Badge>
    }
    case 'error': { return <Badge variant='danger' dot title={engine.message}>{CONTENT.engineError}</Badge>
    }
  }
}
