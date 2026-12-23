# RFC 0002: Symbols

Status: accepted. The language and runtime parts are implemented in version 0.1

## Problem

Asking an intuition layer costs time, and its answers can vary. When the same reading has led to the same good outcome many times, the agent should simply know what to do.

## Proposal

A `symbol` is a named rule that was learned instead of written:

```muni
symbol give_room from 48 trials {
  when human.stress >= 0.15 and human.stress <= 0.4 {
    intend gently.yield_space()
  }
}
```

It moves through four steps.

1. **Observe.** The intuition layer interprets a cue, and an action runs.
2. **Verify.** The action was allowed, and the invariants held.
3. **Reinforce.** The goals of the agent were closer afterwards, often enough that it is unlikely to be luck.
4. **Crystallize.** The pattern is written into the program as a `symbol`, and the program is checked again.

A symbol that stops working is removed the same way.

## Why this is safe

A symbol can only `intend` actions that the program already declares. It cannot add an action, widen a range or touch an invariant. Even a bad symbol is only a bad suggestion. The changed program still has to pass `muni check` before it can run.

Symbols are ordinary source text, so people can read, edit, review and delete them.

## What tools need

`muni run --trace` writes one JSON object per tick, with the sensed values, the cues and their readings, every suggestion and what became of it, and the distance to the goals. This is enough to learn symbols, and any tool can do it. The format is `TickRecord` in [`interfaces/`](../interfaces/).

## Open questions

- What evidence should a shared symbol carry, so that others can judge it?
- When do two symbols overlap enough to be merged?
