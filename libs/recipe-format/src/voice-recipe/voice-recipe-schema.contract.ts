import { PARLER_SPEAKERS } from './voice-recipe.contract.ts'

/**
 * The JSON schema (draft 2020-12) of a voice recipe, versions 1, 2 and 3 (Parler-TTS). The Rust core applies the
 * same rules, and also refuses a voice that is in the blend twice, which a schema cannot say.
 */
export const VOICE_RECIPE_SCHEMA = {
  $schema:              'https://json-schema.org/draft/2020-12/schema',
  $id:                  'https://github.com/verogic/voigic/schemas/voice-recipe-3.json',
  title:                'voigic voice recipe',
  type:                 'object',
  additionalProperties: false,
  required:             ['format', 'name', 'engine', 'language', 'speed'],
  properties:           {
    format: { enum: ['voigic.voice/1', 'voigic.voice/2', 'voigic.voice/3'] },
    name:   { type: 'string', minLength: 1 },
    engine: {
      type:                 'object',
      additionalProperties: false,
      required:             ['id', 'version', 'modelSha256'],
      properties:           {
        id:          { enum: ['kokoro', 'parler-tts'] },
        version:     { enum: ['1.0', 'mini-1'] },
        modelSha256: { type: 'string', pattern: '^[0-9a-f]{64}$' },
      },
    },
    parler: {
      type:                 'object',
      additionalProperties: false,
      required:             ['pitch', 'rate', 'expressiveness', 'reverberation', 'clarity', 'seed'],
      properties:           {
        speaker:        { enum: [...PARLER_SPEAKERS] },
        gender:         { enum: ['female', 'male'] },
        pitch:          { type: 'integer', minimum: -3, maximum: 3 },
        rate:           { type: 'integer', minimum: -3, maximum: 3 },
        expressiveness: { type: 'integer', minimum: -3, maximum: 3 },
        reverberation:  { type: 'integer', minimum: -3, maximum: 3 },
        clarity:        { type: 'integer', minimum: -3, maximum: 3 },
        seed:           { type: 'integer', minimum: 0, maximum: 4_294_967_295 },
      },
    },
    blend: {
      type:  'array',
      items: {
        type:                 'object',
        additionalProperties: false,
        required:             ['voice', 'weight'],
        properties:           {
          voice:  { type: 'string', minLength: 1 },
          weight: { type: 'number', exclusiveMinimum: 0 },
        },
      },
    },
    language:       { enum: ['en-gb', 'en-us', 'pt-br', 'es', 'fr-fr', 'it', 'hi', 'zh', 'ja'] },
    speed:          { type: 'number', minimum: 0.5, maximum: 2 },
    pitchSemitones: { const: 0 },
    transformers:   {
      type:                 'object',
      additionalProperties: false,
      properties:           {
        pitchSemitones:   { type: 'number', minimum: -12, maximum: 12 },
        formantSemitones: { type: 'number', minimum: -6, maximum: 6 },
        equaliserDb:      { type: 'array', minItems: 5, maxItems: 5, items: { type: 'number', minimum: -12, maximum: 12 } },
        attack:           { type: 'number', minimum: -100, maximum: 100 },
        sustain:          { type: 'number', minimum: -100, maximum: 100 },
        compression:      { type: 'number', minimum: 0, maximum: 100 },
        melody:           {
          type:                 'object',
          additionalProperties: false,
          required:             ['source', 'amount', 'glideMs'],
          properties:           {
            source:         { enum: ['notes', 'voice'] },
            amount:         { type: 'number', minimum: 0, maximum: 100 },
            glideMs:        { type: 'number', minimum: 0, maximum: 200 },
            seed:           { type: 'integer', minimum: 0, maximum: 4_294_967_295 },
            scale:          { enum: ['chromatic', 'major', 'minor', 'pentatonic', 'blues'] },
            rangeSemitones: { type: 'number', minimum: 1, maximum: 24 },
            notesPerSecond: { type: 'number', minimum: 0.5, maximum: 12 },
            voice:          { type: 'string', minLength: 1 },
            depth:          { type: 'number', minimum: 0, maximum: 300 },
          },
          oneOf: [
            { properties: { source: { const: 'notes' } }, required: ['seed', 'scale', 'rangeSemitones', 'notesPerSecond'] },
            { properties: { source: { const: 'voice' } }, required: ['voice', 'depth'] },
          ],
        },
      },
    },
  },
  dependentSchemas: { transformers: { properties: { format: { enum: ['voigic.voice/2', 'voigic.voice/3'] } } } },
  oneOf:            [
    {
      required:   ['parler'],
      properties: {
        format:   { const: 'voigic.voice/3' },
        engine:   { properties: { id: { const: 'parler-tts' }, version: { const: 'mini-1' } } },
        language: { enum: ['en-gb', 'en-us'] },
        blend:    { maxItems: 0 },
      },
    },
    {
      required:   ['blend'],
      not:        { required: ['parler'] },
      properties: {
        format: { enum: ['voigic.voice/1', 'voigic.voice/2'] },
        engine: { properties: { id: { const: 'kokoro' }, version: { const: '1.0' } } },
        blend:  { minItems: 1 },
      },
    },
  ],
} as const
