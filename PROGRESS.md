# Progress

Last update: 2026-12-15 (milestone 4). The plan is the founder's `apps/voigic/development-plan.md` (verogic project folder). This file is the short map between sessions.

## Milestones

| # | Milestone | Status | Done when |
|---|---|---|---|
| 0 | Workspace | **done** (2026-12-15) | The repository exists with smith, CI, the slices empty, the ADRs, PROGRESS.md and licences.md |
| 1 | Speak from the command line | **done** (2026-12-15) | `voigic speak --recipe r.json "text"` writes a WAV that matches kokoro-onnx for the same blend |
| 2 | Installs | **done** (2026-12-15) | `voigic doctor` and `voigic install` fetch the model, the voices and espeak-ng with pinned hashes and consent, on Windows |
| 3 | Voice designer | **done** (2026-12-15) | The desktop app blends voices, plays the test sentence, compares A/B and saves recipes. The device check catches silent output |
| 4 | Narration | **done** (2026-12-15) | Script to blocks, pauses, the pronunciation list, export of WAV, WebVTT, SRT, transcript and timing JSON |
| 5 | Bridge | to do | `website/videos` narrates with a voigic recipe. Both pargic videos render with the new voice |
| 6 | Release | to do | Signed Windows installer, GitHub release, product page on verogic.com, entry in the claims register |
| 7 | macOS and Linux | to do | The same installs and device check on both, with their own pinned downloads |

## Done

- Milestone 0 (2026-12-15): smith workspace made with `smith new` and `smith add` (smith 3.20.2). Projects `apps/desktop` (React, Tauri, Jest, ESLint, `@verogic/react` 0.21, Tailwind 4), `apps/cli` (crate `voigic`), `libs/core` (crate `voigic-core`) and `libs/recipe-format` (`@voigic/recipe-format`). The ten core slices exist as empty modules. ADRs 0001 to 0007, `docs/installing.md`, `docs/licences.md`, MIT `LICENSE`. `smith verify`, `cargo check`, `cargo clippy -D warnings` and `cargo fmt --check` pass, and so does `cargo check` of `apps/desktop/src-tauri`.

- Milestone 1 (2026-12-15), built: `voigic speak --recipe r.json "text"` writes a 16-bit PCM WAV. Slices in `libs/core`: `voice_recipe` (read, validate, normalise), `voice_blend` (`.npz` voice file, weighted sum in `f32`), `speak` (phonemizer 3.6 punctuation rules, Kokoro vocabulary, style row, librosa trim), `export` (WAV as libsndfile 1.2 writes it), `integrations/espeak_ng` (the program, one call for each chunk), `integrations/onnx_runtime` (`ort` with `load-dynamic`, ADR 0008). `libs/recipe-format` has the TypeScript types and the JSON schema of the recipe. ADRs 0008 and 0009.
- Measured: for the same phonemes, the samples equal kokoro-onnx 0.6.1 exactly (difference 0) in the three golden cases (`libs/core/tests/golden`, en-gb, en-us, pt-br, 1 to 3 voices, speeds 0.9 to 1.2). A whole `voigic speak` WAV was byte-identical to kokoro-onnx plus `soundfile.write(..., "PCM_16")`. The phonemes equal phonemizer for 18 test sentences out of 18, with espeak-ng's library behind a stand-in program.

- Milestone 1, closed: with the real espeak-ng 1.52.0 program both golden tests pass. An extracted espeak-ng needs `--path` to its data folder, so `EspeakNg::find` passes the folder beside the program when it holds `espeak-ng-data`.
- Milestone 2 (2026-12-15): `voigic install <kokoro|onnxruntime|espeak-ng|all> [--yes] [--from <folder>] [--plan] [--json]` and `voigic doctor [--speak] [--json]`. Core slices `runtime_install` (pins, consent, curl download with progress and stop, sha256, zip and MSI extraction, `~/.voigic/runtimes`) and `doctor` (one search order for every runtime, report, device check with a silence policy). `speak` uses the same search. Verified on Windows 11 x64: the three runtimes installed from the official addresses, `doctor --speak` passed (1.37 s of audio, peak 0.72), and the golden tests are bit-identical with the downloaded ONNX Runtime and espeak-ng.

- Milestone 3 (2026-12-15): the desktop window. Front end with `@verogic/react` 0.22 (`data-product="voigic"`, desk density): first-start wizard (Stepper: what voigic needs, install with progress and stop, device check that plays the sentence), voice designer (SplitView with the 54 voices, filter, weight sliders, Inspector with Voice, Compare A/B and Recipe tabs, Surprise me, open and save recipes, drop a recipe file), status bar and toasts. Rust side: commands for the report, install with progress events, the device check, the engine and speech as WAV bytes, recipe files. Native menu (File, Edit, View, Help with About and Licences). Hardening as in daygic: no browser keys (reload, print, find, zoom, devtools in release), no default context menu, a cut/copy/paste menu in text fields, external links to the system browser, a dropped file never navigates, text selection only in fields, strict CSP, two dialog permissions. NSIS installer (current user, MIT licence page): `voigic_0.0.0_x64-setup.exe`, 2.83 MiB.
- Verified: lint, types and 23 Jest tests; the whole flow in a browser with the stand-in core (`src/testing`); the release `voigic.exe` opens its window. Not verified by hand: the native window with real speech and the installer run.

- Milestone 4 (2026-12-15): narration. Core slice `narration` (script to blocks and sentences, Markdown marks, pause tags, abbreviations, the pronunciation list with IPA or respellings, sentence timing, long sentences split at their clauses), `export` (WebVTT, SRT, transcript, timing JSON, MP3) and `integrations/ffmpeg`. `voigic narrate`. The window's Narration view: script, blocks with their own Play button, pronunciation editor, export, a block cache so only changed blocks are spoken again, and a Voice designer / Narration switch. `docs/narration.md`.
- Desktop polish (2026-12-15): the File menu alone opens and saves recipes (no toolbar buttons or name field). The recipe takes its name from its file, and the window title shows it, with `*` for unsaved changes ("Untitled – voigic" before the first save). The views are outline tabs on the left, each in its own tab panel, so the switch animates. The voice designer uses a flush SplitView (`@verogic/react` 0.24): no gap above the panes, Surprise me at the foot of the voices, the test sentence at the foot of the settings, and 440 px at least for each pane. File > Settings… (Ctrl+,) opens a dialog with the theme (System, Light, Dark, kept between starts, also on the native frame) and the speech parts with Check this computer. Plugins will join it later.
- Verified: 14 narration and 4 export tests; `voigic narrate` on a Markdown script with a pronunciation list wrote all six files with real speech (3 blocks, 13.3 s), and the caption times show the 0.35 s, 0.8 s and tag pauses. The view runs in a browser with the stand-in core.
- Fixed on the way: the core started espeak-ng, curl and msiexec with a console window, which flashes in the desktop app. `shared/background_process` starts them with `CREATE_NO_WINDOW`.

## Remaining

- Milestone 5 (bridge): voigic's side is done. `voigic speak --jobs` reads the same `{ text, file, speed }` list as the website's `speak-kokoro.py` and loads the model once (tested with real speech). The website change is the founder's: [docs/bridge.md](docs/bridge.md) gives the exact edit of `website/videos/tools/write-narration.ts`.
- Milestone 6 (release), prepared on 2026-12-15: ADR 0010 (window hardening), a release workflow for a draft installer (replaced later the same day by smith's release), the desktop crates in `docs/licences.md`. The installer was tested on this PC: silent install into a folder, the installed window opened, silent uninstall left no files, registry entry or shortcut.
- Releases (2026-12-15): smith releases the desktop app from conventional commits on main. `[projects.desktop.release]` in smith.toml gives installers for Windows x64, macOS arm64 and x64, and Linux x64 (`voigic-<version>-<platform>.<ext>` with checksums), published as a GitHub Release with no draft. The versions in the files stay 0.0.0; smith writes the released version when it builds. The first run (desktop@0.1.0) published the release, but every assets job failed: smith hands the build command SMITH_VERSION=0.1.0, and the smith launcher reads that variable as the smith version to download. To fix in smith; then run the assets again with the workflow's assets_tag input.
- macOS and Linux setup (2026-12-15): the wizard installs ONNX Runtime from its official .tgz (1.32.0; 1.23.2 on Intel Macs, the last built for them, which `ort` accepts from 1.17) and espeak-ng with the package manager (Homebrew; apt-get, dnf, pacman or zypper through pkexec). voigic finds packaged programs in /opt/homebrew/bin, /usr/local/bin, /usr/bin and /bin, because a desktop app does not get the shell's PATH. Checked by unit tests and by compiling for Linux and macOS; not yet run on a Mac or a Linux computer.
- Still the founder's: buy a code-signing certificate and sign; publish the release; the product page on verogic.com; the claims register; the lawyer's check of the espeak-ng reading; the third-party notices file (MPL-2.0 crates included).
- GitHub: `verogic/voigic` exists and holds 7d342b9. Later commits are local: this session's `git push` was refused by the permission check, so the founder pushes.
- Logo (2026-12-15): `assets/brand` holds the symbol and the wordmark; the app icons and the favicon come from the symbol. The colour is `#dd3c92`, the family hue `pink`. The window uses `@verogic/react` 0.24 with `data-product="voigic"` and `ProductLogo`.
- `libs/recipe-format` runs Jest with `--passWithNoTests`: it holds types and a schema only.

## Decisions

- Rust slice folders are snake_case (`features/voice_recipe`), as a Rust module name cannot hold `-`.
- `libs/core` uses the `features` and `integrations` zones of the plan, not slices directly under `src/`.
- MIT is proposed, not final (ADR 0003). A lawyer checks the espeak-ng reading before milestone 6 (ADR 0007).
- A block longer than 510 phonemes is refused, not split. Narration (milestone 4) splits scripts into sentences.
- `voigic speak` writes 16-bit PCM like the website's `speak-kokoro.py` (`floor(x * 32768)`, as libsndfile 1.2), so its files can replace the old ones.
- ONNX Runtime is a pinned download too (1.32.0, the version kokoro-onnx used for the golden samples), not only espeak-ng and the model. Without it nothing speaks.
- The espeak-ng MSI is extracted with `msiexec /a`, not installed: no administrator rights, no registry entry. winget stays as the "show me the command" choice.
- Downloads use the `curl` that Windows includes, as loomgic does; progress comes from the size of the file being written.
- Search order for every runtime: named, environment variable, `~/.voigic/runtimes`, then the computer's own copy.
- The device check counts audio as silent when its peak is under 0.001 or a sample is not a number.
- The golden tests are `#[ignore]` (they need the 325 MB model); CI runs the unit tests only.
- The window keeps the Rust engine loaded after the first use (`Engine`), and resets it after an install.
- In a plain browser during development, the front end uses a stand-in core with a tone, so the screens can be checked without Tauri. A release build refuses it.
- The installer installs for the current user only, with no administrator rights, like the runtimes.
- The window program is `voigic.exe` (`mainBinaryName`), the same name as the CLI. They live in different folders.
- A pause tag adds silence; it does not replace the sentence pause. Sentence pause 0.35 s, paragraph pause 0.8 s, clause pause 0.15 s, tags at most 10 s.
- IPA in the pronunciation list goes between slashes; anything else is a respelling. Whole words, any case, the longest entry first.
- The timing JSON is `voigic.timing/1`, times in seconds rounded to milliseconds. Captions have one cue for each sentence.
- MP3 is LAME VBR quality 2 through FFmpeg. voigic finds FFmpeg (`VOIGIC_FFMPEG`, then the PATH) and never installs it.
- The window does not offer "regenerate a block": Kokoro is deterministic, so the same input gives the same audio. The block cache speaks again only the blocks whose text, voice or pronunciation list changed.
- The window reads `.txt`, `.md` and `.json` files only, at most 2 MiB, so a page cannot ask the core for any other file.
- Recipe files (2026-12-15): the window saves `.voigic` (still JSON) and opens `.voigic` and `.json`. The installers associate `.voigic` with voigic (`bundle.fileAssociations`). Windows and Linux pass the file as an argument, macOS as `RunEvent::Opened`; the single-instance plugin hands a second start's files to the open window. The files wait in `LaunchFiles` until the engine is ready. Checked on Windows: a start with a file opens it, and a second start opens its file in the same window; the MSI and NSIS installers register `.voigic`. Not checked on macOS or Linux. A recipe that starts with a UTF-8 byte-order mark does not open (PowerShell 5 writes one).
- File icon (2026-12-15): `.voigic` files show the design system's voigic file icon (`assets/Logos/voigic-file.svg`, copied to `apps/desktop/src-tauri/icons/voigic-file/` with the .ico, .icns and PNGs that `tauri icon` made from it). Tauri's file association has no icon setting, so each installer adds it: an NSIS hook and a WiX fragment set `DefaultIcon` (`src-tauri/installers/`), `src-tauri/Info.plist` declares the type with `voigic-file.icns` on macOS, and the .deb and .rpm install a MIME type (`application/x-voigic-recipe`) with hicolor icons. The AppImage registers no file type. Checked on Windows after installing 0.4.0: `.voigic` files show the file icon and open in voigic. Not yet checked on macOS or Linux.
