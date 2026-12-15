# Bridge to the verogic videos (milestone 5)

The verogic website narrates its product videos with `website/videos/tools/write-narration.ts`. Today that script calls `tools/speak-kokoro.py` (kokoro-onnx in Python) with one fixed voice, `bf_lily`. Milestone 5 makes it use a voigic recipe. The change is in the website repository, so the founder makes it; voigic already has what it needs.

## What voigic gives

`voigic speak --recipe <file> --jobs -` reads the same JSON list that `speak-kokoro.py` reads on standard input, `[{ "text", "file", "speed" }]`. It loads the model once and writes one 16-bit PCM WAV file for each job, as `soundfile.write(..., "PCM_16")` does. `speed` replaces the recipe's speed for that job. For the same voice and speed the samples equal kokoro-onnx's (`libs/core/tests/golden`).

## The change in `write-narration.ts`

1. Replace the `VOICE` constant with the path of a recipe, for example `const RECIPE = process.env.VOIGIC_RECIPE ?? 'videos/voices/verogic-narrator.json'`, and keep the recipe file in the website repository.
2. In `speak()`, replace the Python call:

   ```ts
   const result = spawnSync('voigic', ['speak', '--recipe', RECIPE, '--jobs', '-'], { input: JSON.stringify(missing), encoding: 'utf8', stdio: ['pipe', 'inherit', 'pipe'] })
   ```

3. In `speechFile()`, hash the recipe file's content in place of `VOICE`, so a change of voice speaks the sentences again.
4. Remove `KOKORO_PYTHON` and `KOKORO_MODEL`. voigic finds its runtimes in `~/.voigic/runtimes` (`voigic install all` once, then `voigic doctor --speak`).
5. A recipe with only `bf_lily` at weight 1, `en-gb` and speed 1 gives the current voice, so the two videos can move first and change voice later.

The website keeps its own timing, captions and `SPOKEN` respellings: it already times each sentence from its WAV file. `voigic narrate` is the simpler path for new videos that do not need the music-bar timing.

## Done when

Both pargic videos render with the voigic recipe (the milestone's check in `PROGRESS.md`).
