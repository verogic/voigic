import { describe, expect, it } from '@jest/globals'

import { directionTag, withTag } from './sentence-direction.algorithm'

describe('directionTag', () => {
  it('writes only the keys that change something', () => {
    expect(directionTag({ speedFactor: 1.23, gainDb: 4, equaliserDb: [0, 0, 0, 5.2, 0], attack: 33, sustain: 0, melody: 'keep' }, 1))
      .toBe('[speed=1.25 gain=+4 eq4000=+5 attack=+35]')
  })

  it('writes melody notes with a seed, and nothing for no change', () => {
    expect(directionTag({ speedFactor: 1, melody: 'notes', melodyScale: 'major', melodyNotesPerSecond: 3, melodyAmount: 80, melodyGlideMs: 80, melodyRangeSemitones: 6 }, 9))
      .toBe('[melody=notes scale=major range=6 rate=3 amount=80 glide=80 seed=9]')
    expect(directionTag({ speedFactor: 1, melody: 'keep' }, 9)).toBe('')
    expect(directionTag('nonsense', 9)).toBe('')
  })

  it('keeps values inside the limits', () => {
    expect(directionTag({ speedFactor: 9, gainDb: -40 }, 1)).toBe('[speed=2 gain=-12]')
  })
})

describe('withTag', () => {
  it('puts the tag at the cursor with one space after it', () => {
    expect(withTag('One. Two.', 5, '[gain=+3]')).toBe('One. [gain=+3] Two.')
    expect(withTag('One.', 0, '[gain=+3]')).toBe('[gain=+3] One.')
    expect(withTag('One.', 4, '[gain=+3]')).toBe('One. [gain=+3] ')
  })
})
