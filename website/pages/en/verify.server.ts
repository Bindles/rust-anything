import { defineHead } from 'void'

export const head = defineHead(() => ({
  title: 'How each port is checked',
  meta: [
    {
      name: 'description',
      content:
        'For every Rust Anything port: what was recorded from the original, the result of replaying it against the Rust, what the recording caught, what gate refuses, and the commands to run it again.',
    },
  ],
}))
