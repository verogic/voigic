import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuShortcut,
  ContextMenuTrigger,
} from '@verogic/react'
import { useRef, useState, type JSX, type MouseEvent, type ReactNode } from 'react'

import { editableField, type FieldCommands } from './text-field.algorithm'
import { captureField, describeField, runFieldCommand, type FieldCommand, type FieldTarget } from './text-field-command.use-case'
import { TEXT_FIELD_MENU_CONTENT as CONTENT } from './text-field-menu.content'

/** The commands before the menu first opens. */
const NO_COMMANDS: FieldCommands = { cut: false, copy: false, paste: false }

/** Props of {@link TextFieldMenu}. */
export interface TextFieldMenuProps {
  /** The window's content. */
  children: ReactNode
}

/**
 * Shows the app's own right-click menu (cut, copy, paste, select all) in text fields, in place
 * of the web view's menu. A right click anywhere else shows no menu.
 *
 * @param props - The window's content.
 * @returns The content inside the menu's trigger.
 */
export function TextFieldMenu ({ children }: TextFieldMenuProps): JSX.Element {
  const targetRef = useRef<FieldTarget | null>(null)
  const [commands, setCommands] = useState<FieldCommands>(NO_COMMANDS)

  function onContextMenu (event: MouseEvent): void {
    const field = editableField(event.target)
    if (field === null) {
      event.preventDefault()

      return
    }
    targetRef.current = captureField(field)
    setCommands(describeField(field))
  }

  function run (command: FieldCommand): void {
    if (targetRef.current !== null) void runFieldCommand(targetRef.current, command)
  }

  return (
    <ContextMenu>
      <ContextMenuTrigger asChild onContextMenu={onContextMenu}>
        <div style={{ display: 'contents' }}>{children}</div>
      </ContextMenuTrigger>
      <ContextMenuContent onCloseAutoFocus={(event) => { event.preventDefault() }}>
        <ContextMenuItem disabled={!commands.cut} onSelect={() => { run('cut') }}>
          {CONTENT.cut}
          <ContextMenuShortcut>Ctrl+X</ContextMenuShortcut>
        </ContextMenuItem>
        <ContextMenuItem disabled={!commands.copy} onSelect={() => { run('copy') }}>
          {CONTENT.copy}
          <ContextMenuShortcut>Ctrl+C</ContextMenuShortcut>
        </ContextMenuItem>
        <ContextMenuItem disabled={!commands.paste} onSelect={() => { run('paste') }}>
          {CONTENT.paste}
          <ContextMenuShortcut>Ctrl+V</ContextMenuShortcut>
        </ContextMenuItem>
        <ContextMenuSeparator />
        <ContextMenuItem onSelect={() => { run('selectAll') }}>
          {CONTENT.selectAll}
          <ContextMenuShortcut>Ctrl+A</ContextMenuShortcut>
        </ContextMenuItem>
      </ContextMenuContent>
    </ContextMenu>
  )
}
