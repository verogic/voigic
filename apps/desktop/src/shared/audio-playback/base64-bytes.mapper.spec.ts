import { describe, expect, it } from '@jest/globals'

import { bytesFromBase64 } from './base64-bytes.mapper'

describe('bytesFromBase64', () => {
  it('gives the bytes of the text', () => {
    expect([...new Uint8Array(bytesFromBase64('UklGRg=='))]).toEqual([82, 73, 70, 70])
    expect(bytesFromBase64('').byteLength).toBe(0)
  })
})
