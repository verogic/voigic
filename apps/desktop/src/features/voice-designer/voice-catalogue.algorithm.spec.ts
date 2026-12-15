import { describe, expect, it } from '@jest/globals'

import { describeVoice, voiceCatalogue } from './voice-catalogue.algorithm'

describe('describeVoice', () => {
  it('reads the accent, the gender and the name', () => {
    expect(describeVoice('bf_emma')).toEqual({ id: 'bf_emma', name: 'Emma', accent: 'b', language: 'en-gb', gender: 'female' })
    expect(describeVoice('am_michael').language).toBe('en-us')
    expect(describeVoice('pm_alex').language).toBe('pt-br')
    expect(describeVoice('jf_alpha')).toMatchObject({ accent: 'j', language: null, gender: 'female' })
  })

  it('keeps a name it does not know as it is', () => {
    expect(describeVoice('custom')).toEqual({ id: 'custom', name: 'custom', accent: null, language: null, gender: null })
  })
})

describe('voiceCatalogue', () => {
  it('puts the version 1 languages first, each by name', () => {
    const ids = voiceCatalogue(['zf_xiaoyi', 'am_adam', 'bm_george', 'bf_emma', 'pf_dora', 'odd']).map((voice) => voice.id)
    expect(ids).toEqual(['bf_emma', 'bm_george', 'am_adam', 'pf_dora', 'zf_xiaoyi', 'odd'])
  })
})
