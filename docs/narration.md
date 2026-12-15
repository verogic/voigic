# Narration

voigic narrates a script with a voice recipe. It writes the audio, the captions, a transcript and the timing of each sentence. The desktop app and `voigic narrate` use the same core (`libs/core/src/features/narration` and `features/export`).

## The script

- A script is a `.txt` or a `.md` file. In Markdown, voigic does not say headings marks, list marks, emphasis marks, code marks, code blocks or link addresses.
- A blank line starts a new block (a paragraph). The captions, the transcript and the timing use blocks and sentences.
- A sentence ends at `.`, `!`, `?` or `…` before a space or the end of the block. A short list of abbreviations (`Dr.`, `Mr.`, `e.g.`, `i.e.`, `etc.` and others) does not end a sentence. A decimal number such as `3.5` does not end a sentence.
- `[0.5s]` or `[2 s]` adds a pause of that length, at most 10 s. Other text in brackets is said.
- A direction tag changes the voice for its own sentence only, for example `[speed=1.2 gain=+4 eq4000=+5 attack=+40] Now listen carefully!`. The values are changes from the recipe: `speed` is a factor (1.2 is 20 % faster); `gain` is a volume change in dB (at most 12, and the loudest sample stays below the peak limit); `pitch` and `formant` add semitones; `eq120`, `eq500`, `eq1500`, `eq4000` and `eq9000` add dB to the equaliser bands; `attack`, `sustain` and `compression` add to the recipe's values. `melody=off` removes the recipe's melody, and `melody=notes` gives the sentence notes, with `scale`, `range`, `rate`, `amount`, `glide` and `seed`. Every result stays inside the recipe limits. A tag with a key that voigic does not know, or a value that is not a number, is said as text. The next sentence speaks with the plain recipe again. In the window, the Directions tab asks a model in Ollama on this computer to write the tag from words such as "louder and faster, with a harder tone", and puts it at the cursor; narration itself reads only the numbers, so the same script always gives the same audio.
- voigic adds 0.35 s of silence after each sentence of a block and 0.8 s between blocks. Kokoro removes the silence at the start and the end of what it says, so these pauses are the only silence.
- One run of the model takes at most 510 phonemes. A longer sentence is split at its commas, semicolons, colons and dashes, with 0.15 s between the parts. When a part is still too long, the narration stops and names the block and the sentence.

## The pronunciation list

A pronunciation list is a JSON file. Each entry gives a word or a phrase, then how to say it:

```json
{
  "format": "voigic.pronunciations/1",
  "entries": [
    { "word": "pargic", "say": "/pˈɑːdʒɪk/" },
    { "word": "voigic", "say": "voy jick" }
  ]
}
```

- IPA between slashes goes to the model as it is, without espeak-ng. Use Kokoro's IPA symbols (the ones that espeak-ng gives for the language).
- Other text is a respelling: voigic says it in place of the word.
- The match ignores case and takes whole words only. When two entries match, the longer one wins.

## The files

`voigic narrate` and the Export tab of the window write these files, with one name:

| File | Content |
|---|---|
| `<name>.wav` | Mono 16-bit PCM at 24 kHz |
| `<name>.mp3` | Only when FFmpeg is on the computer and you ask for it: LAME, variable bit rate quality 2 |
| `<name>.vtt` | WebVTT captions, one cue for each sentence |
| `<name>.srt` | SRT captions, one numbered cue for each sentence |
| `<name>.txt` | The transcript, one paragraph for each block |
| `<name>.timing.json` | `voigic.timing/1`: each block and sentence with its start and end in seconds |

The times come from the length of the audio of each sentence, so they are exact for sentences. Word times need Whisper and come in version 2.

voigic does not install FFmpeg. It finds it with `VOIGIC_FFMPEG`, then the PATH. On Windows: `winget install --id Gyan.FFmpeg -e`.

## Commands

```
voigic narrate --recipe docs/examples/verogic-narrator.json --script docs/examples/intro.md --pronunciations docs/examples/pronunciations.json
voigic narrate --recipe r.json --script s.txt --out out/take-1 --mp3 --json
```

Without `--out`, the files go beside the script, with its name. `--json` writes one JSON line before each block (`event: block`) and one at the end (`event: done` or `event: failed`).

## In the window

The Narration view holds the script on the left, and the blocks, the pronunciation list and the export on the right. Each block plays on its own. The window keeps the audio of each block for the same voice, block text and pronunciation list, so after an edit only the changed blocks are spoken again. Kokoro gives the same samples for the same input, so a block that did not change sounds the same.
