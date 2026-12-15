/** The words of the Directions tab. */
export const DIRECTION_CONTENT = {
  intro:       'Change the voice for one sentence. Put the cursor at the start of the sentence in the script, say how it should sound, and a model on this computer (Ollama) writes a direction tag. The tag changes only that sentence.',
  modelLabel:  'Model',
  promptLabel: 'How this sentence should sound',
  placeholder: 'Louder and faster, with a harder tone.',
  ask:         'Write the direction',
  asking:      'The model is thinking…',
  tagLabel:    'Direction tag',
  noChange:    'The model changed nothing.',
  insert:      'Put it in the script',
  discard:     'Discard',
  failed:      'The model gave no usable answer',
  noOllama:    'Ollama does not run on this computer, or it has no model. Install it from ollama.com, pull a model (for example `ollama pull qwen3:8b`), and look again. You can also type a tag yourself, such as [speed=1.2 gain=+3 attack=+30].',
  retry:       'Look again',
  keys:        'Keys: speed (a factor), gain (dB), pitch and formant (semitones), eq120, eq500, eq1500, eq4000, eq9000 (dB), attack, sustain, compression, and melody=notes or melody=off with scale, range, rate, amount, glide and seed.',
} as const
