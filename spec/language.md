# The Muni language, version 0.1

This describes what the compiler accepts today. It can change while Muni is experimental.

## A file

A file contains constants and agents. Comments start with `//`. Line breaks have no meaning.

```muni
const SAFE_DISTANCE = 0.8m
const TOP_SPEED: speed = 1.5m/s
```

## Numbers, units and types

Numbers are exact: `0.1` is one tenth, and nothing is ever rounded silently. A unit follows the number without a space.

| Type | Units |
| :--- | :--- |
| `ratio` | none, or `%` |
| `length` | `m`, `cm`, `mm`, `km` |
| `mass` | `kg`, `g` |
| `time` | `s`, `ms` |
| `angle` | `deg` |
| `speed` | `m/s`, `cm/s` |
| `acceleration` | `m/s2` |
| `turn_rate` | `deg/s` |
| `force` | `N` |
| `torque` | `Nm` |

Radians are missing because a degree is not an exact number of radians.

Expressions use `+`, `-`, `*`, `/` and parentheses. Units are checked, so a length cannot be added to a force. One side of `*` must be a constant, and so must the right side of `/`. This keeps every proof fast.

## Agents

These items can appear in any order.

### Settings

```muni
state: observed.seeing      // required, from the `observed` domain
intent: aligned.careful     // required, from the `aligned` domain
tick: 100ms                 // optional; then `tick` can be used in expressions
confidence: 0.6             // optional; how well a cue must match (default 0.5)
```

`muni intents` lists every state.

### Quantities

```muni
sense distance(self, human): length in 0m..5m drift 1.5m/s * tick
sense object.fragility: ratio in 0..1
var torque.limit: torque in 0Nm..20Nm = 8Nm
```

- `sense` is read from the world. `drift` is how far it can move on its own during one tick. Without `drift` it can jump anywhere in its range.
- `var` belongs to the agent. If it has a range, staying inside is proved like an invariant.
- A name can have dots, and can look like a call. `distance(self, human)` is one name, not a computation.

### Start

```muni
start when distance(self, human) >= 1m and human.stress <= 0.5
```

The agent refuses to start unless this is true.

### Actions and reflexes

```muni
action approach(step: length in 0m..0.3m): aligned.exploring
  requires distance(self, human) >= 1.3m
{
  distance(self, human) -= step
  torque.limit = 10Nm
}

reflex retreat: reflex.release {
  distance(self, human) += 0.2m
}

fallback retreat
```

- Every parameter has a range. The intuition layer can pick any value in it.
- `requires` must be true for the action to run.
- The body says what changes. A `sense` quantity can only be moved with `+=` and `-=`, which describes the expected effect in the world. It must have a `drift`.
- All right-hand sides use the values from before the action, and each quantity can be changed once.
- An `action` has an `aligned` intent, by default the agent's. A `reflex` has a `reflex` state and no parameters.
- `fallback` names a reflex without `requires`. It runs whenever nothing else can.

### Perception

```muni
perceive environment {
  when human.stress is sensed with "subtle hesitation" {
    intend gently.yield_space()
  }
  when human.stress <= 0.2 and distance(self, human) > 2m {
    intend approach(0.1m)
  }
}
```

- `is sensed with "..."` asks the intuition layer how well a sensed quantity matches a cue. The cue is free text.
- Conditions are joined with `and`.
- `gently`, `calmly` and `firmly` limit the intuition layer to the lower, middle or upper third of every parameter's range. Without a manner it has the whole range. With exact amounts it has no choice.

### Symbols

```muni
symbol give_room from 48 trials {
  when human.stress >= 0.15 and human.stress <= 0.4 {
    intend gently.yield_space()
  }
}
```

A symbol is a pattern that has proved itself in practice. It works like a `perceive` block, except that hand-written rules win ties. `from ... trials` records the evidence. See [RFC 0002](../rfcs/0002-symbols.md).

### Invariants and goals

```muni
invariant safe {
  assert distance(self, human) >= 0.8m
  assert grip.force <= 5N when object.wear > 50%
}

goal keep_company {
  prefer distance(self, human) <= 2m
}
```

Invariants are proved. Goals are not: the runtime measures how far the agent is from meeting them, which is what learning uses.

## One tick

1. Read every `sense` quantity, and check it against its range and the drift since the last tick.
2. Find the rules whose conditions are true and whose cues match with at least `confidence`.
3. Sort the suggestions by confidence. Conditions without a cue count as fully certain. Hand-written rules come before symbols, and otherwise the order in the file decides.
4. Run the first suggestion whose `requires` is true. If the intuition layer reported a `risk` state, only reflexes are considered.
5. If nothing is left, or an assumption was broken, run the fallback.
