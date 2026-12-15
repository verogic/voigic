import { describe, expect, it } from '@jest/globals'

import { isBrowserShortcut, type KeyChord } from './browser-defaults.algorithm'

function chord (key: string, patch: Partial<KeyChord> = {}): KeyChord {
  return { key, ctrlKey: false, metaKey: false, altKey: false, shiftKey: false, ...patch }
}

describe('isBrowserShortcut', () => {
  it('blocks reload, print, find again and history', () => {
    expect(isBrowserShortcut(chord('r', { ctrlKey: true }), false)).toBe(true)
    expect(isBrowserShortcut(chord('P', { metaKey: true }), false)).toBe(true)
    expect(isBrowserShortcut(chord('F5'), false)).toBe(true)
    expect(isBrowserShortcut(chord('F3'), false)).toBe(true)
    expect(isBrowserShortcut(chord('ArrowLeft', { altKey: true }), false)).toBe(true)
  })

  it('blocks find and the browser zoom, which voigic does not have', () => {
    for (const key of ['f', '+', '=', '-', '0']) {
      expect(isBrowserShortcut(chord(key, { ctrlKey: true }), false)).toBe(true)
    }
  })

  it('keeps editing keys and the app shortcuts', () => {
    for (const key of ['c', 'v', 'x', 'a', 'z', 'y', 'o', 's', ',']) {
      expect(isBrowserShortcut(chord(key, { ctrlKey: true }), false)).toBe(false)
    }
    expect(isBrowserShortcut(chord('r'), false)).toBe(false)
    expect(isBrowserShortcut(chord('ArrowLeft'), false)).toBe(false)
  })

  it('opens the developer tools only in a development build', () => {
    expect(isBrowserShortcut(chord('F12'), false)).toBe(true)
    expect(isBrowserShortcut(chord('F12'), true)).toBe(false)
    expect(isBrowserShortcut(chord('I', { ctrlKey: true, shiftKey: true }), false)).toBe(true)
    expect(isBrowserShortcut(chord('I', { ctrlKey: true, shiftKey: true }), true)).toBe(false)
  })
})
