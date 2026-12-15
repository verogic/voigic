import { isRecipeFile, recipeNameOfFile } from './recipe-file.policy'

describe('isRecipeFile', () => {
  it('accepts voigic recipes and older json recipes, in any case', () => {
    expect(isRecipeFile('C:\\voices\\narrator.voigic')).toBe(true)
    expect(isRecipeFile('/home/me/old.JSON')).toBe(true)
  })

  it('refuses other files', () => {
    expect(isRecipeFile('/home/me/script.txt')).toBe(false)
    expect(isRecipeFile('/home/me/voigic')).toBe(false)
  })
})

describe('recipeNameOfFile', () => {
  it('drops the recipe extension only', () => {
    expect(recipeNameOfFile('narrator.voigic')).toBe('narrator')
    expect(recipeNameOfFile('old.json')).toBe('old')
    expect(recipeNameOfFile('notes.txt')).toBe('notes.txt')
  })
})
