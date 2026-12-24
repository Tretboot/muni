# RFC 0007: Teams

Status: accepted, implemented in version 0.3

## Problem

An agent is proved with everybody else as part of its environment. That is enough for rules about itself. It is not enough for rules that several agents share. Two chargers can each check that there is room for 2 A more, decide to take it in the same minute, and blow the fuse. Neither did anything wrong.

## Proposal

A `team` names its members, links the quantities that are really the same thing, and adds invariants over all of them. The [language](../spec/language.md#teams) describes the syntax.

A tick of a team is one action of every member. All of them see the same moment and act at the same time. The compiler proves three things:

1. The invariants of the team hold when it starts.
2. They hold after every combination of allowed actions, with every parameter and every drift.
3. For each linked quantity, the `drift` that one member assumed when it was proved alone covers what the others can do to it.

The third point is what holds the proof together. Without it, a member could rely on a promise that nobody made.

## Why this is safe

It is the same induction as for one agent, over all members at once. Suppose that all invariants hold now. By (3) every member's assumption about the others is true for this tick, so its own proof applies and its invariants hold afterwards. By (2) those of the team do as well.

To the kernel, a combination is one more set of linear facts. It has not changed.

An invariant of the team is only checked against members that can change what it is about. Members that cannot do so change nothing in it.

At run time a member whose assumption was broken takes the fallback, and so does everybody else, because the invariants of the team rest on all of their proofs.

Tests build random teams and run the accepted ones in a worst-case world with a random intuition layer. Their invariants have to hold in every tick.

## Alternatives

- **Taking turns** would make it enough to check one action at a time. Real systems do not wait for each other, and the example above is exactly what taking turns hides.
- **Contracts between agents**, where each promises something and relies on the promises of others, scale to large teams. `drift` is already the simplest contract of this kind. More general ones can come later without changing what a team means.
- **Finding links by name** saves typing, but two agents may both have a `gap` that is not the same one. A wrong guess would make a proof wrong, so links are written down.

## Limits

- The number of combinations grows with every member. Above 5000 the compiler refuses instead of guessing.
- The members are fixed. A team cannot gain or lose one while it runs.
- Messages can be late or get lost. A linked value is assumed to be the one from the beginning of the tick.

## Open questions

- How can a value that arrives late be described? A `drift` that covers one more tick is a start.
- Can many equal members be proved once, for any number of them?
