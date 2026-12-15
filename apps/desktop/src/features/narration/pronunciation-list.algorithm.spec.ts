import { entriesFromJson, isIpa, pronunciationList } from './pronunciation-list.algorithm'

describe('pronunciationList', () => {
  it('trims the rows and leaves out the empty ones', () => {
    expect(pronunciationList([
      { word: ' pargic ', say: ' /pˈɑːdʒɪk/ ' },
      { word: 'voigic', say: '' },
      { word: '', say: 'x' },
    ])).toEqual({ format: 'voigic.pronunciations/1', entries: [{ word: 'pargic', say: '/pˈɑːdʒɪk/' }] })
  })
})

describe('entriesFromJson', () => {
  it('reads a list file', () => {
    expect(entriesFromJson('{"format":"voigic.pronunciations/1","entries":[{"word":"a","say":"b"}]}')).toEqual([{ word: 'a', say: 'b' }])
  })

  it('refuses other files', () => {
    expect(() => entriesFromJson('{"format":"voigic.voice/1"}')).toThrow('voigic.pronunciations/1')
  })
})

describe('isIpa', () => {
  it('tells IPA from a respelling', () => {
    expect(isIpa('/pˈɑːdʒɪk/')).toBe(true)
    expect(isIpa('par jick')).toBe(false)
    expect(isIpa('//')).toBe(false)
  })
})
