import { describe, expect, it } from '@jest/globals'

import { withBandGain } from './transformers.algorithm'

describe('withBandGain', () => {
  it('sets one band and leaves the others', () => {
    expect(withBandGain([0, 0, 0, 0, 0], 3, -4)).toEqual([0, 0, 0, -4, 0])
  })
})
