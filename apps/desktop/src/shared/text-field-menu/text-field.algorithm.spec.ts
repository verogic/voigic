import { describe, expect, it } from '@jest/globals'

import { fieldCommands } from './text-field.algorithm'

describe('fieldCommands', () => {
  it('allows every command on a selection in an editable field', () => {
    expect(fieldCommands(true, true)).toEqual({ cut: true, copy: true, paste: true })
  })

  it('allows only paste in an editable field with no selection', () => {
    expect(fieldCommands(true, false)).toEqual({ cut: false, copy: false, paste: true })
  })

  it('allows only copy in a read-only field', () => {
    expect(fieldCommands(false, true)).toEqual({ cut: false, copy: true, paste: false })
  })
})
