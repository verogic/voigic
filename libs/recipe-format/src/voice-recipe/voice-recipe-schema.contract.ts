/**
 * The JSON schema (draft 2020-12) of a voice recipe, versions 1 and 2. The Rust core applies the
 * same rules, and also refuses a voice that is in the blend twice, which a schema cannot say.
 */
export const VOICE_RECIPE_SCHEMA = {
  $schema:              'https://json-schema.org/draft/2020-12/schema',
  $id:                  'https://github.com/verogic/voigic/schemas/voice-recipe-2.json',
  title:                'voigic voice recipe',
  type:                 'object',
  additionalProperties: false,
  required:             ['format', 'name', 'engine', 'blend', 'language', 'speed'],
  properties:           {
    format: { enum: ['voigic.voice/1', 'voigic.voice/2'] },
    name:   { type: 'string', minLength: 1 },
    engine: {
      type:                 'object',
      additionalProperties: false,
      required:             ['id', 'version', 'modelSha256'],
      properties:           {
        id:          { const: 'kokoro' },
        version:     { const: '1.0' },
        modelSha256: { type: 'string', pattern: '^[0-9a-f]{64}$' },
      },
    },
    blend: {
      type:     'array',
      minItems: 1,
      items:    {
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
  dependentSchemas: { transformers: { properties: { format: { const: 'voigic.voice/2' } } } },
} as const
