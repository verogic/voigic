// Lint AND formatting for every Node project: @monosmith/eslint-config carries the
// TypeScript rules, JavaScript Standard Style and the vertical-slice rules.
// This is a front-end workspace, so the front-end slice roles are on.
// Add your own blocks after the spread; later blocks win.
import monosmith from '@monosmith/eslint-config'

export default [
  ...monosmith({ verticalSlices: { roles: ['hook', 'content', 'fixture', 'style', 'mock'] } }),
  // The verogic tokens come from another stylesheet (tokens.css), so the CSS check cannot know them.
  { files: ['**/*.css'], rules: { 'css/no-invalid-properties': ['error', { allowUnknownVariables: true }] } },
  // Tailwind CSS v4 at-rules (@source) are valid in the stylesheets that import Tailwind.
  { files: ['**/*.css'], rules: { 'css/no-invalid-at-rules': 'off' } },
]
