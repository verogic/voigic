import type { MenuCommand } from '../../integrations/tauri-core'

/** A key press, as far as the menu shortcuts need it. */
export interface ShortcutChord {
  key:      string
  ctrlKey:  boolean
  metaKey:  boolean
  shiftKey: boolean
  altKey:   boolean
}

/**
 * The menu item of a key press. On Windows the web view takes the key presses before the native
 * menu, so the page answers the shortcuts that the menu shows.
 *
 * @param chord - The key press.
 * @returns The menu item, or `null` for any other key.
 */
export function menuShortcut (chord: ShortcutChord): MenuCommand | null {
  if (!(chord.ctrlKey || chord.metaKey) || chord.altKey) return null
  const key = chord.key.toLowerCase()
  if (chord.shiftKey) return key === 's' ? 'save-recipe-as' : null
  switch (key) {
    case 'n': { return 'new-voice'
    }
    case 'o': { return 'open-recipe'
    }
    case 's': { return 'save-recipe'
    }
    case ',': { return 'open-settings'
    }
    case '1': { return 'show-designer'
    }
    case '2': { return 'show-narration'
    }
    default: { return null
    }
  }
}
