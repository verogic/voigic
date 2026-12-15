import { describe, expect, it } from '@jest/globals'

import { surpriseBlend } from './surprise-blend.algorithm'

/** A source that repeats the given numbers. */
function sequence (...numbers: number[]): () => number {
  let index = 0

  return () => numbers[index++ % numbers.length]
}

const VOICES = ['bf_emma', 'bf_lily', 'bm_george', 'am_adam', 'pf_dora']

describe('surpriseBlend', () => {
  it('picks 2 or 3 different voices of the pronunciation', () => {
    for (const seed of [0, 0.3, 0.6, 0.99]) {
      const blend = surpriseBlend(VOICES, 'en-gb', sequence(seed, 0.5, 0.1, 0.9, 0.7))
      const picked = Object.keys(blend)
      expect(picked.length).toBeGreaterThanOrEqual(2)
      expect(picked.length).toBeLessThanOrEqual(3)
      expect(picked.every((voice) => voice.startsWith('b'))).toBe(true)
      expect(Object.values(blend).every((weight) => weight >= 0.2 && weight <= 1)).toBe(true)
    }
  })

  it('takes what there is when the pronunciation has few voices', () => {
    const blend = surpriseBlend(VOICES, 'pt-br', sequence(0.9))
    expect(Object.keys(blend)).toEqual(['pf_dora'])
    expect(surpriseBlend([], 'en-us', Math.random)).toEqual({})
  })
})
