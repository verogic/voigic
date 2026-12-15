import { describe, expect, it } from '@jest/globals'

import { describeQuestion, settingChanges, settingsFromAnswer } from './describe-voice.algorithm'

const plain = { speed: 1 }
const seed = (): number => 42

describe('settingsFromAnswer', () => {
  it('keeps values inside the limits and on the slider steps', () => {
    const next = settingsFromAnswer({ speed: 3, pitchSemitones: 2.3, equaliserDb: [0, 4.2, 0, -30, 0], compression: 37, melody: 'keep' }, plain, seed)
    expect(next.speed).toBe(2)
    expect(next.transformers).toMatchObject({ pitchSemitones: 2.5, equaliserDb: [0, 4, 0, -12, 0], compression: 35 })
  })

  it('keeps the current value when the model leaves one out or gives nonsense', () => {
    const current = { speed: 1.2, transformers: { attack: 30 } }
    expect(settingsFromAnswer({ speed: 'fast', melody: 'keep' }, current, seed)).toMatchObject({ speed: 1.2, transformers: { attack: 30 } })
    expect(settingsFromAnswer(null, current, seed).speed).toBe(1.2)
  })

  it('starts, keeps and removes a note melody', () => {
    const notes = settingsFromAnswer({ melody: 'notes', melodyScale: 'blues', melodyNotesPerSecond: 3 }, plain, seed)
    expect(notes.transformers?.melody).toMatchObject({ source: 'notes', seed: 42, scale: 'blues', notesPerSecond: 3 })
    const again = settingsFromAnswer({ melody: 'notes', melodyScale: 'minor' }, notes, () => 7)
    expect(again.transformers?.melody?.seed).toBe(42)
    expect(settingsFromAnswer({ melody: 'off' }, notes, seed).transformers?.melody).toBeUndefined()
  })
})

describe('settingChanges', () => {
  it('lists only what changed', () => {
    const changes = settingChanges(plain, { speed: 0.9, transformers: { equaliserDb: [0, 3, 0, 0, 0] } })
    expect(changes).toEqual([
      { label: 'Speed', before: '1×', after: '0.9×' },
      { label: 'Equaliser 500 Hz', before: '0 dB', after: '+3 dB' },
    ])
  })
})

describe('describeQuestion', () => {
  it('gives the current settings and the description', () => {
    const question = describeQuestion('  warmer  ', plain)
    expect(question).toContain('"speed":1')
    expect(question).toContain('"melody":"off"')
    expect(question.endsWith('warmer')).toBe(true)
  })
})
