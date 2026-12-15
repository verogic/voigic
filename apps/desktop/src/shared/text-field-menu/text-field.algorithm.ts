/** The input types a person types text into. */
const TEXT_INPUTS = new Set(['text', 'search', 'email', 'url', 'tel', 'password', 'number'])

/** Which commands of the text-field menu can run. */
export interface FieldCommands {
  cut:   boolean
  copy:  boolean
  paste: boolean
}

/**
 * The text field under the pointer, if there is one: a text area, a text input or an
 * editable element.
 *
 * @param target - The element under the pointer.
 * @returns The field, or `null` when the element is not a text field.
 */
export function editableField (target: EventTarget | null): HTMLElement | null {
  if (target instanceof HTMLTextAreaElement) return target
  if (target instanceof HTMLInputElement) return TEXT_INPUTS.has(target.type) ? target : null
  if (!(target instanceof HTMLElement) || !target.isContentEditable) return null

  return target
}

/**
 * Which commands can run in a field: cut needs a selection in a field the user may change,
 * copy needs a selection, and paste needs a field the user may change.
 *
 * @param editable - Whether the user may change the field's text.
 * @param hasSelection - Whether some text is selected.
 * @returns The commands that can run.
 */
export function fieldCommands (editable: boolean, hasSelection: boolean): FieldCommands {
  return { cut: editable && hasSelection, copy: hasSelection, paste: editable }
}
