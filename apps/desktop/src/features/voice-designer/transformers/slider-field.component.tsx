import { Field, Slider } from '@verogic/react'
import type { JSX } from 'react'

/** Props of {@link SliderField}. */
export interface SliderFieldProps {
  label:  string
  hint?:  string
  range:  { min: number, max: number }
  step:   number
  value:  number
  format: (value: number) => string
  onSet:  (value: number) => void
}

/**
 * A labelled slider with its value, and a hint under it when there is one.
 *
 * @param props - The label, the hint, the range, the step, the value, its format and the change handler.
 * @returns The field.
 */
export function SliderField ({ label, hint, range, step, value, format, onSet }: SliderFieldProps): JSX.Element {
  return (
    <Field label={label} hint={hint}>
      <Slider
        aria-label={label}
        min={range.min}
        max={range.max}
        step={step}
        showValue
        formatValue={format}
        value={[value]}
        onValueChange={([next]) => { onSet(next) }}
      />
    </Field>
  )
}
