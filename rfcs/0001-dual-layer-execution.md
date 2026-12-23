# RFC 0001: Dual-layer execution

Status: accepted, implemented in version 0.1

## Problem

An agent that works with people has to react to things that cannot be specified exactly, such as hesitation in someone's movement. Learned models are good at this and cannot be proved correct. Formal proofs are reliable and cannot describe hesitation. Using only one of them gives an agent that is either unsafe or tone-deaf.

## Proposal

Split every decision into two layers with a one-way trust relation.

```text
        sensed values and cues
                 |
                 v
  +-----------------------------+
  | 1. Intuition layer          |   ranks suggestions; may be wrong
  +--------------+--------------+
                 | suggestions
                 v
  +-----------------------------+
  | 2. Proof core               |   decides what may run
  +--------------+--------------+
                 |
        +--------+---------+
        v                  v
    allowed now       not allowed now
        |                  |
        v                  v
   act in the world    proven fallback
        |
        v
  +-----------------------------+
  | 3. Symbols                  |   keeps what worked (RFC 0002)
  +-----------------------------+
```

The proof happens once, before the program runs. It covers every action, every parameter value and every allowed drift of the environment. At run time only the `requires` conditions are evaluated, which takes a few exact additions and multiplications.

The safety of an agent therefore does not depend on the intuition layer at all. A better model makes the agent more helpful. A worse one makes it fall back more often.

## Decisions

- **A fallback is mandatory.** It has to keep every invariant from any allowed situation. Finding out that no such response exists is one of the most useful things the compiler can say.
- **Linear arithmetic only.** The proofs are fast, complete for what they cover, and easy to check. When a claim is false there is always a concrete counterexample to show.
- **Small checker.** The prover outputs a certificate and a separate kernel checks it, so the prover can be changed freely.
- **Nuance selects within a proven range.** The words `gently`, `calmly` and `firmly` have a precise meaning and need no trust.
- **The engine is replaceable.** It connects through a trait or a [text protocol](../spec/engine-protocol.md), and the repository contains a simple reference layer.

## Alternatives

- **Checking each suggestion with a solver at run time** allows richer conditions, but adds unpredictable delays, and can find out too late that no safe response is left.
- **Letting the model produce proofs** is compatible with this design, since the kernel does not care who found a certificate.

## Open questions

- How should several agents share an invariant?
- Can ranges and drift be estimated from data, with an honest error margin?
- Which nonlinear facts are worth supporting, for example by bounding them with lines?
