import { describe, expect, it } from '@jest/globals'

import { compactTransformers, fullTransformers, NEUTRAL_TRANSFORMERS } from './voice-transformers.mapper.ts'

describe('compactTransformers', () => {
  it('keeps only the values that change the voice', () => {
    expect(compactTransformers(undefined)).toBeUndefined()
    expect(compactTransformers(NEUTRAL_TRANSFORMERS)).toBeUndefined()
    expect(compactTransformers({ ...NEUTRAL_TRANSFORMERS, pitchSemitones: -3, compression: 40 })).toEqual({ pitchSemitones: -3, compression: 40 })
    expect(compactTransformers({ equaliserDb: [0, 2, 0, 0, 0] })).toEqual({ equaliserDb: [0, 2, 0, 0, 0] })
  })
})

describe('fullTransformers', () => {
  it('fills the missing values with 0', () => {
    expect(fullTransformers({ attack: 50 })).toEqual({ ...NEUTRAL_TRANSFORMERS, attack: 50 })
  })
})
