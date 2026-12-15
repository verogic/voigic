# ADR 0010: The window is a desktop app, not a web page

- Status: accepted
- Date: 2026-12-15

## Context

The voigic window is a Tauri 2 web view. Without changes it behaves as a browser: it reloads with F5, prints with Ctrl+P, finds with Ctrl+F, zooms with Ctrl and the wheel, opens the browser context menu, follows links inside the window and opens a dropped file as a page. daygic already solved this for the verogic apps.

## Decision

voigic takes daygic's approach and adds what a voice tool needs:

- The front end blocks the browser keys (reload, print, view source, find, zoom, history, new window, devtools) and Ctrl+wheel zoom (`shared/browser-defaults`). Development builds keep reload and devtools. The window config also turns off the zoom keys.
- The browser context menu is off. Text fields get a small Cut, Copy, Paste and Select all menu (`shared/text-field-menu`, from daygic).
- Text is selectable only in fields and in elements marked `selectable` (paths, commands, written files).
- A navigation guard (`features/navigation_guard`) keeps the web view on its own page. An `http(s)` link opens in the system browser; anything else is blocked. A dropped file never makes the web view navigate: the window reads a dropped recipe or script through the core.
- The CSP allows the window's own files only, with `object-src`, `base-uri`, `form-action`, `frame-src` and `frame-ancestors` closed. The prototype of the page is frozen.
- The page has two permissions beyond the core's events: the open and save dialogs. It has no file system, shell or opener permission. The core reads `.txt`, `.md` and `.json` files only, at most 2 MiB, and writes only recipes, pronunciation lists and narration exports.
- A native menu (File, Edit, View, Help) gives the shortcuts, About voigic and the link to the licences.
- Outside programs start with no console window (`libs/core/src/shared/background_process`).
- The Windows installer is NSIS, for the current user, with no administrator rights, with the MIT licence page and `licences.md` beside the program. The program is `voigic.exe`.

## Consequences

- A user cannot reach a state that only a browser has (a blank page after reload, a zoomed layout, a page opened from a dropped file).
- The front end needs a stand-in core to run in a plain browser during development (`apps/desktop/src/testing`). A release build refuses it.
- The installer is not signed yet. Windows SmartScreen warns on first start until the founder signs it (milestone 6).
