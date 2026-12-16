import { describe, expect, it } from '@jest/globals'

import { blendEntries, blendShares, designFromRecipe, recipeFileName, recipeFromDesign, START_PARLER_VOICE, withWeight } from './voice-blend.algorithm'

describe('blendEntries', () => {
  it('keeps voices above 0, the heaviest first', () => {
    expect(blendEntries({ af_heart: 0.2, bf_emma: 0.8, am_adam: 0 })).toEqual([
      { voice: 'bf_emma', weight: 0.8 },
      { voice: 'af_heart', weight: 0.2 },
    ])
  })
})

describe('blendShares', () => {
  it('normalises to percent that add up to 100', () => {
    expect(blendShares({ a: 1, b: 1, c: 1 })).toEqual({ a: 34, b: 33, c: 33 })
    expect(blendShares({ bf_emma: 0.8, af_heart: 0.2 })).toEqual({ bf_emma: 80, af_heart: 20 })
    expect(blendShares({ x: 0.3 })).toEqual({ x: 100 })
    expect(blendShares({})).toEqual({})
  })
})

describe('withWeight', () => {
  it('sets, clamps and removes weights', () => {
    expect(withWeight({}, 'a', 0.5)).toEqual({ a: 0.5 })
    expect(withWeight({ a: 0.5 }, 'a', 2)).toEqual({ a: 1 })
    expect(withWeight({ a: 0.5, b: 0.1 }, 'a', 0)).toEqual({ b: 0.1 })
  })
})

describe('recipeFromDesign', () => {
  const sha = 'a'.repeat(64)

  it('makes a recipe that round-trips', () => {
    const design = { name: ' verogic narrator ', blend: { bf_emma: 0.8, af_heart: 0.2 }, language: 'en-gb' as const, speed: 1 }
    const recipe = recipeFromDesign(design, sha)
    expect(recipe).toEqual({
      format:         'voigic.voice/1',
      name:           'verogic narrator',
      engine:         { id: 'kokoro', version: '1.0', modelSha256: sha },
      blend:          [{ voice: 'bf_emma', weight: 0.8 }, { voice: 'af_heart', weight: 0.2 }],
      language:       'en-gb',
      speed:          1,
      pitchSemitones: 0,
    })
    expect(designFromRecipe(recipe)).toEqual({ ...design, name: 'verogic narrator' })
  })

  it('makes version 2 only when a transformer changes the voice', () => {
    const design = { name: 'giant', blend: { am_adam: 1 }, language: 'en-us' as const, speed: 1 }
    expect(recipeFromDesign({ ...design, transformers: { pitchSemitones: 0 } }, sha)).toMatchObject({ format: 'voigic.voice/1', pitchSemitones: 0 })
    const recipe = recipeFromDesign({ ...design, transformers: { pitchSemitones: -7, formantSemitones: -4, attack: 0 } }, sha)
    expect(recipe).toMatchObject({ format: 'voigic.voice/2', transformers: { pitchSemitones: -7, formantSemitones: -4 } })
    expect(recipe).not.toHaveProperty('pitchSemitones')
    expect(designFromRecipe(recipe).transformers).toEqual({ pitchSemitones: -7, formantSemitones: -4 })
  })

  it('keeps the speed in range and refuses an empty blend', () => {
    expect(recipeFromDesign({ name: '', blend: { a: 1 }, language: 'en-us', speed: 3 }, sha)).toMatchObject({ name: 'untitled voice', speed: 2 })
    expect(() => recipeFromDesign({ name: 'x', blend: {}, language: 'en-us', speed: 1 }, sha)).toThrow('no voice')
  })
})

describe('recipeFromDesign with Parler-TTS', () => {
  const sha = 'b'.repeat(64)

  it('makes a version 3 recipe in English with no blend, and reads it back', () => {
    const recipe = recipeFromDesign({ name: 'Story', blend: { bf_emma: 1 }, language: 'fr-fr', speed: 1, engine: 'parler-tts', parler: START_PARLER_VOICE }, sha)
    expect(recipe).toMatchObject({ format: 'voigic.voice/3', engine: { id: 'parler-tts', version: 'mini-1', modelSha256: sha }, blend: [], language: 'en-gb' })
    expect(recipe.parler).toMatchObject({ speaker: 'Jon', gender: undefined })
    expect(designFromRecipe(recipe)).toMatchObject({ engine: 'parler-tts', parler: recipe.parler })
  })

  it('gives a voice without a named speaker a gender', () => {
    const parler = { ...START_PARLER_VOICE, speaker: undefined }
    expect(recipeFromDesign({ name: 'x', blend: {}, language: 'en-us', speed: 1, engine: 'parler-tts', parler }, sha).parler).toMatchObject({ gender: 'female' })
  })
})

describe('recipeFileName', () => {
  it('makes a safe file name', () => {
    expect(recipeFileName('verogic Narrator!')).toBe('verogic-narrator.voigic')
    expect(recipeFileName('  ')).toBe('voice.voigic')
  })
})
