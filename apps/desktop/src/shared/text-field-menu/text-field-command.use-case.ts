import { fieldCommands, type FieldCommands } from './text-field.algorithm'

/** A command of the text-field menu. */
export type FieldCommand = 'cut' | 'copy' | 'paste' | 'selectAll'

/** The field the menu opened on, with the selection it had then. */
export interface FieldTarget {
  field: HTMLElement
  range: Range | null
}

/**
 * Keeps the field and its selection when the menu opens, because the menu takes the focus.
 *
 * @param field - The text field under the pointer.
 * @returns The field and a copy of the page's selection.
 */
export function captureField (field: HTMLElement): FieldTarget {
  const selection = globalThis.getSelection()
  const range = selection !== null && selection.rangeCount > 0 ? selection.getRangeAt(0).cloneRange() : null

  return { field, range }
}

/**
 * Which commands can run in the field now.
 *
 * @param field - The text field under the pointer.
 * @returns The commands that can run.
 */
export function describeField (field: HTMLElement): FieldCommands {
  if (field instanceof HTMLInputElement || field instanceof HTMLTextAreaElement) {
    const editable = !field.readOnly && !field.disabled
    const start = field.selectionStart ?? 0
    const end = field.selectionEnd ?? 0

    return fieldCommands(editable, end > start)
  }

  return fieldCommands(true, (globalThis.getSelection()?.toString() ?? '') !== '')
}

/**
 * Gives the focus and the selection back to the field, then runs the command in it. Paste
 * reads the clipboard and types its text, so undo still works.
 *
 * @param target - The field and its selection.
 * @param command - The command to run.
 * @returns A promise that settles when the command ran.
 */
export async function runFieldCommand (target: FieldTarget, command: FieldCommand): Promise<void> {
  target.field.focus()
  if (target.range !== null && target.field.isContentEditable) {
    const selection = globalThis.getSelection()
    selection?.removeAllRanges()
    selection?.addRange(target.range)
  }
  if (command === 'paste') {
    const text = await navigator.clipboard.readText()
    document.execCommand('insertText', false, text)

    return
  }
  document.execCommand(command)
}
