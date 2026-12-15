/**
 * The JSON schema (draft 2020-12) of a voice recipe. The Rust core applies the same rules, and
 * also refuses a voice that is in the blend twice, which a schema cannot say.
 */
export const VOICE_RECIPE_SCHEMA = {
  $schema:              'https://json-schema.org/draft/2020-12/schema',
  $id:                  'https://github.com/verogic/voigic/schemas/voice-recipe-1.json',
  title:                'voigic voice recipe',
  type:                 'object',
  additionalProperties: false,
  required:             ['format', 'name', 'engine', 'blend', 'language', 'speed'],
  properties:           {
    format: { const: 'voigic.voice/1' },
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
    language:       { enum: ['en-gb', 'en-us', 'pt-br'] },
    speed:          { type: 'number', minimum: 0.5, maximum: 2 },
    pitchSemitones: { const: 0 },
  },
} as const
