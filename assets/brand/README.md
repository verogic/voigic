# voigic brand files

The voigic colour is the magenta `#dd3c92` (read from the SVG files). It is the `pink` hue of the verogic family palette. The files come from the verogic logo exports (`assets/exported-logos/voigic` and `voigic-symbol`, 15 December 2026); copy them again from there, never redraw them.

| File | Use |
|---|---|
| `voigic-symbol.svg` | The symbol alone (a speech bubble with sound bars), transparent background. The README header and the window favicon use it. |
| `voigic-symbol.png` | The symbol at 2048 × 2048. `smith tauri icon assets/brand/voigic-symbol.png -p desktop --yes` makes the app icons in `apps/desktop/src-tauri/icons` from it. |
| `voigic.svg` | The wordmark. |

The verogic design system (`ProductLogo` in `@verogic/react`) will own the wordmark once its release knows voigic.
