# Muni

> **Where mathematical proof meets human intuition — a self-evolving, intent-driven language for embodied AI and world models.**

![Status](https://img.shields.io/badge/status-experimental%20%2F%20RFC-blue)
![Paradigm](https://img.shields.io/badge/paradigm-Intent--Driven%20%2B%20Formal%20Verification-emerald)
![Target](https://img.shields.io/badge/target-AI%20Agents%20%26%20World%20Models-orange)
![License](https://img.shields.io/badge/license-MIT-lightgrey)

[한국어](README.ko.md)

Muni is a small language for systems that act in the real world, near people: a robot, a room, a vehicle, a battery or a software agent. You describe what such an agent senses, what it may do, and what must never happen. Then:

- An **intuition layer** reads cues such as "subtle hesitation" and suggests what to do. It can be a lookup table or a large model, and it is allowed to be wrong.
- A **proof core** shows, before the program ever runs, that no suggestion can break your rules. It takes a few milliseconds.

If a suggestion is not provably safe at that moment, the agent does something that is.

## Example

This is a shortened version of [`examples/observer.muni`](examples/observer.muni).

```muni
agent Observer {
  state: observed.seeing
  intent: aligned.careful

  // What the robot senses, and how fast it can change on its own.
  sense distance(self, human): length in 0m..5m drift 0.15m
  sense human.stress: ratio in 0..1 drift 0.1

  start when distance(self, human) >= 1m

  // The one response that is safe in every situation.
  reflex retreat {
    distance(self, human) += 0.2m
  }

  action yield_space(step: length in 0.15m..0.4m): aligned.gentle {
    distance(self, human) += step
  }

  action approach(step: length in 0m..0.3m): aligned.exploring
    requires distance(self, human) >= 1.25m
  {
    distance(self, human) -= step
  }

  fallback retreat

  // Intuition: suggestions, from nuance and context.
  perceive environment {
    when human.stress is sensed with "subtle hesitation" {
      intend gently.yield_space()
    }
    when human.stress <= 0.2 {
      intend calmly.approach()
    }
  }

  // Proof: what holds at every tick, whatever is suggested.
  invariant safe_boundary {
    assert distance(self, human) >= 0.8m
  }
}
```

Change `1.25m` to `1.2m`, and the program is rejected with a situation in which it would fail:

```text
error: cannot prove that `distance(self, human) >= 0.8m` holds after `approach`
   = counterexample: distance(self, human) = 1.20625m, step = 0.2875m, ...
```

## Try it

You need [Rust](https://rustup.rs) 1.82 or later. The `muni` command lives in [muni-cli](https://github.com/softkid/muni-cli):

```bash
cargo install --git https://github.com/softkid/muni-cli
```

```bash
muni new greeter.muni
```

```bash
muni run greeter.muni --world worst
```

## Key ideas

**Intent is part of the type system.** Every state belongs to one of four domains, and the compiler enforces what each may do.

| Domain | Meaning | Rule |
| :--- | :--- | :--- |
| `risk` | Something is off | Can be reported, but never declared as an intent. While it is reported, only reflexes run |
| `aligned` | Constructive, goal-directed behavior | The only domain an `action` or an agent's intent can have |
| `observed` | What is perceived | Describes the agent's state, never an action |
| `reflex` | A fixed response | Has no parameters, so there is nothing for intuition to choose |

**Manner is safe by construction.** `gently`, `calmly` and `firmly` pick from the lower, middle and upper third of an action's range. The whole range is proved, so nuance changes how an action feels and never whether it is safe.

**Proofs are simple arithmetic.** The prover looks for numbers to multiply your assumptions by so that they add up to a contradiction. A [kernel of about 100 lines](compiler/src/proof/kernel.rs) redoes the multiplication and addition with exact fractions. Only the kernel decides what counts as proved.

**Common behavior is ready to use.** `use std.space.keep_distance(other = human)` adds a proven way of keeping a distance. The [standard library](spec/standard-library.md) is copied into your agent and proved together with it, so you do not have to trust it.

**Agents can share a rule.** Two chargers that each behave well can still blow a fuse together. A [`team`](spec/language.md#teams) proves what holds when all of its members act at the same time, whatever each of them chooses.

**Assumptions can be tested.** A simulator in any language can be [the world of an agent](spec/world-protocol.md). When its physics do not match what you declared, the run says which assumption was broken.

**The vocabulary can grow.** A `symbol` is a pattern that worked often enough to be written down as a plain rule. It goes through the same checks as everything else, so learning cannot weaken a proof.

## What is and is not guaranteed

If `muni check` accepts a program, its invariants hold at every tick **as long as the world behaves as declared**: sensors stay within their range and `drift`, and actions have their stated effect. The runtime checks these assumptions on every reading. When one is broken it says so and runs the fallback, but the proof no longer covers that moment.

Muni is a research prototype. It has not been audited and must not be relied on to keep people safe. [Guarantees and limits](spec/guarantees.md) lists what you have to trust.

## Repository

| Folder | Contents |
| :--- | :--- |
| [`spec/`](spec/language.md) | The language, its standard library, its guarantees, and the protocols for engines and simulators |
| [`roadmap/`](roadmap/v1.md) | What comes next, and how we know that it is done |
| [`rfcs/`](rfcs/) | Design decisions, and [how to propose one](rfcs/README.md) |
| [`examples/`](examples/) | Programs to start from, including one that is wrong on purpose |
| [`bridges/`](bridges/) | Simulators as the world of an agent, including one with real physics |
| [`compiler/`](compiler/) | Parser, intent types and proof core, with no dependencies |
| [`interfaces/`](interfaces/) | How to connect a robot, a simulator or your own intuition layer |
| [`playground/`](playground/) | The compiler in a web page, to try programs without installing anything |
| [`runtime/`](runtime/) | Runs proven agents, with a reference intuition layer and a simulated world |

## Roadmap

Muni is meant for every system that acts in the real world, not only for robots. [Version 1](roadmap/v1.md) completes the core. More kinds of quantities, physics simulation, safety across several agents and a playground are done. A first release with binaries, and values that come from many people, are still missing.

## Contributing

Muni is at an early stage. We welcome people interested in formal verification, type systems, robotics and human-friendly programming. Open an issue to share an idea or propose an RFC.

Muni was inspired by Rust, by Anthropic's Rattle, and by the runtime-assurance approach of pairing an untrusted controller with a verified one.

## License

[MIT](LICENSE)
