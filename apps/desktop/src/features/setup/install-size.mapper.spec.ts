import { describe, expect, it } from '@jest/globals'

import { megabytes, percentDone } from './install-size.mapper'

describe('megabytes', () => {
  it('shows one decimal', () => {
    expect(megabytes(325_532_387)).toBe('325.5 MB')
    expect(megabytes(0)).toBe('0.0 MB')
  })
})

describe('percentDone', () => {
  it('stays from 0 to 100', () => {
    expect(percentDone(50, 200)).toBe(25)
    expect(percentDone(300, 200)).toBe(100)
    expect(percentDone(5, 0)).toBe(0)
  })
})
