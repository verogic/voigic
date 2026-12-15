import { describe, expect, it } from '@jest/globals'

import { startMelody, withBandGain } from './transformers.algorithm'

describe('withBandGain', () => {
  it('sets one band and leaves the others', () => {
    expect(withBandGain([0, 0, 0, 0, 0], 3, -4)).toEqual([0, 0, 0, -4, 0])
  })
})

describe('startMelody', () => {
  it('gives each source the fields it needs', () => {
    expect(startMelody('notes', 9)).toMatchObject({ source: 'notes', seed: 9, scale: 'pentatonic', rangeSemitones: 12, notesPerSecond: 4 })
    expect(startMelody('voice', 9)).toMatchObject({ source: 'voice', voice: 'am_michael', depth: 150 })
  })
})
