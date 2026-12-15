import { clockTime, fileStem, folderOf, isMarkdownPath } from './script-file.algorithm'

describe('script files', () => {
  it('knows Markdown by its extension', () => {
    expect(isMarkdownPath('C:\\v\\intro.MD')).toBe(true)
    expect(isMarkdownPath('/v/intro.txt')).toBe(false)
  })

  it('takes the name and the folder of a path', () => {
    expect(fileStem('C:\\videos\\intro.take.md')).toBe('intro.take')
    expect(fileStem('/v/.hidden')).toBe('.hidden')
    expect(folderOf('C:\\videos\\intro.md')).toBe('C:\\videos')
    expect(folderOf('intro.md')).toBe('')
  })

  it('writes times as minutes and seconds', () => {
    expect(clockTime(0)).toBe('0:00.0')
    expect(clockTime(65.34)).toBe('1:05.3')
    expect(clockTime(59.96)).toBe('1:00.0')
  })
})
