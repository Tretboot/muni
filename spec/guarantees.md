# Guarantees and limits

## The guarantee

Suppose `muni check` accepts a program, and suppose that while it runs:

- each `sense` reading is within its declared range,
- between ticks each reading changes by the action's stated effect plus at most its `drift`, and a sensor at the end of its range stays there,
- exactly one action or reflex runs per tick.

Then every `invariant` and every range of a `var` is true at every tick, for every possible behavior of the intuition layer.

The proof is by induction. The invariants hold at the start. Each action keeps them whenever its `requires` is true, for every value of its parameters, and the fallback keeps them always. The runtime only runs an action when its `requires` is true. For a team, the step is one action of every member, in every combination.

## What happens when an assumption is broken

The runtime compares every reading with what the assumptions allow. If a reading is missing or outside, the tick is marked with the reason, every suggestion is held back, and the fallback runs. The same happens while an invariant is false. In a team this holds back every member, because they are proved together. This is a best effort: outside its assumptions the proof says nothing.

## What you have to trust

- **Your declarations.** A `drift` that is too small, or an effect that the robot does not have, makes the proof meaningless. Invariants say only what you wrote. Parts of the standard library declare things too, such as how fast someone can come closer, and you choose those numbers.
- **The kernel** (`compiler/src/proof/kernel.rs`) and the exact arithmetic below it. The prover is not trusted, since the kernel checks its output.
- **The step from program to proof** (`compiler/src/proof/mod.rs`), the parser, the copying of parts (`compiler/src/parts.rs`) and the type checker. If these misread a program, the wrong statement is proved. Tests compare them with simulated runs of random programs in a worst-case world, which is evidence and not a proof.
- **The runtime** that picks and carries out actions, and the Rust compiler that builds all of this.

The intuition layer is not trusted. It can return nonsense, crash or hang. An engine in a separate process that takes too long is stopped.

## What is not covered

- **Time.** Muni does not prove that a tick finishes in time.
- **Between ticks.** Invariants are about the moments when the agent reads its sensors.
- **Liveness.** A program that always falls back is safe and useless. `goal` measures progress but proves nothing.
- **Agents outside a team.** A [team](language.md#teams) is proved together. Any other agent is part of the environment, and must be covered by `drift`.
- **Members of a team that do not keep time together.** The proof assumes that they sense the same moment and act in the same tick. If they run on different machines, something has to make sure of that.
- **Nonlinear facts.** Products of two changing values are rejected.
- **Very large proofs.** The prover gives up at a limit and reports the claim as not proved. It never guesses.

If numbers become too long to represent exactly at run time, the agent stops with an error instead of rounding. Repeatedly scaling a `var`, as in `x = x * 0.9`, will eventually do this. A robot needs its own safe behavior for when its controller stops.

Muni has not been audited. Do not rely on it to keep people safe.
