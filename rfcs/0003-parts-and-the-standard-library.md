# RFC 0003: Parts and the standard library

Status: accepted, implemented in version 0.2

## Problem

Most agents near people need the same things: keep a distance, move slowly when someone is close, limit a force. Every program writes them again, and the numbers are easy to get wrong. A step back that is slightly shorter than the person's next step is enough to lose the proof.

Agents have to share such pieces without having to trust them.

## Proposal

### Parts

A `part` is a group of agent items with parameters. `use` copies it into an agent:

```muni
part soft_hold(strongest: force = 5N) {
  var grip.force: force in 0N..strongest = 0N
  reflex let_go: reflex.release { grip.force = 0N }
  action hold(amount: force in 0N..strongest) { grip.force = amount }
  fallback let_go
}

agent Helper {
  state: observed.touching
  intent: aligned.gentle
  use soft_hold(strongest = 3N)
}
```

- Parameters are constants, and arguments are given by name. A parameter of type `name` stands for a word, so `distance(self, other)` can become `distance(self, human)`.
- A part has everything an agent has, except the settings that belong to the whole agent, symbols, and other parts.
- Copying is all that happens. There is no hiding, no renaming and no overriding. Two items with the same name are an error.

### Two additions that make parts fit together

**`guard`.** A part that keeps a distance has to hold back every action that would let the distance shrink unnoticed, including actions it has never heard of. `guard distance(self, human) >= 0.95m` adds this condition to the `requires` of every action that does not change `distance(self, human)`. An action that does change it has to state its own condition. The fallback is never guarded, because it must always be able to run.

**Several fallbacks.** Each part can bring its own. They run together as one reflex, and they may not change the same quantity.

### The standard library

The library is a set of parts that come with the compiler, named `std.<module>.<part>`. They are written in Muni, in [`compiler/std/`](../compiler/std/).

- **Scope.** A part belongs in the library if agents of different kinds need it, and if it promises something that can be proved. Drivers, robot models and learned behavior do not belong there.
- **Names.** A module is named after what it is about, such as `space` or `touch`. A part is named after what it does. Quantities use the names in the [list of the library](../spec/standard-library.md), so that parts can work together. Parameters for the same thing have the same name in every part.
- **Loading.** The library is built into the compiler. Checking a program reads no other file and no network, so the same compiler gives the same answer everywhere.
- **Tests.** Every part is proved alone or with the parts it names, in every combination, and over a wide range of numbers.
- **Changes.** The library has the version of the compiler. The rules are in [RFC 0004](0004-versions-and-compatibility.md).

## Why this is safe

Parts disappear before names are resolved. What the prover sees is the agent with the lines copied in, and a test compares the resulting proof problems with those of the same agent written by hand. A wrong part, or two parts whose numbers do not fit, therefore leads to a rejected program and never to a wrong proof.

`guard` only adds conditions to `requires`, so it can only make an agent do less. The joined fallback is proved like any other action.

The copying itself has to be trusted in the same way as the parser, since it decides which statement is proved. It knows nothing about proofs.

What a part *declares* still has to be true. `keep_distance` assumes a highest closing speed, and its proof means nothing if people move faster.

## Alternatives

- **Proving a part once and reusing the proof** would be faster for large programs. It needs rules for how promises combine, which is hard to explain and easy to get wrong. A proof takes milliseconds, so there is no need yet.
- **Including files by path** makes a program depend on what else is on the disk. Sharing parts between projects needs a design of its own.
- **Renaming on a clash** would allow the same part twice, but then nobody can tell from the program what an action is called.

## Open questions

- How should projects share parts with each other?
- Should a part be able to say which other parts it needs, for a better message?
- Can one agent keep a distance from several people, each with their own name?
