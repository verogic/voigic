import { describe, expect, it } from '@jest/globals'

import { menuShortcut, type ShortcutChord } from './menu-shortcut.algorithm'

function chord (key: string, patch: Partial<ShortcutChord> = {}): ShortcutChord {
  return { key, ctrlKey: true, metaKey: false, shiftKey: false, altKey: false, ...patch }
}

describe('menuShortcut', () => {
  it('maps the shortcuts that the menu shows', () => {
    expect(menuShortcut(chord('o'))).toBe('open-recipe')
    expect(menuShortcut(chord('S'))).toBe('save-recipe')
    expect(menuShortcut(chord('S', { shiftKey: true }))).toBe('save-recipe-as')
    expect(menuShortcut(chord('n', { ctrlKey: false, metaKey: true }))).toBe('new-voice')
    expect(menuShortcut(chord('2'))).toBe('show-narration')
    expect(menuShortcut(chord(','))).toBe('open-settings')
  })

  it('ignores other keys', () => {
    expect(menuShortcut(chord('o', { ctrlKey: false }))).toBeNull()
    expect(menuShortcut(chord('c'))).toBeNull()
    expect(menuShortcut(chord('s', { altKey: true }))).toBeNull()
  })
})
