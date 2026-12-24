# RFC 0004: Versions and compatibility

Status: accepted, in force since version 0.2

## Problem

Programs, engines and learned symbols outlive the compiler that they were written for. Nothing says yet what may change between versions and who has to be told.

## Proposal

There are three things that others rely on, and each has its own rule.

### The language and the standard library

They share the version of the compiler. Before 1.0, the second number increases when a program that used to be accepted can be rejected or can mean something else. New reserved words count. From 1.0 on, that takes a new first number.

Some changes are always allowed, because they are needed to be safe:

- A program that was accepted by mistake may be rejected. The [change log](../CHANGELOG.md) says so.
- The prover may accept more programs.

For a part of the standard library, its parameters, the names it adds to the agent and its invariants are the promise. Weakening an invariant or a default that affects safety counts as a change of meaning.

### The intent states

The four domains are fixed. The [list of states](../spec/language.md#intent-states) is closed: programs and engines cannot add their own.

- Adding a state is a compatible change to the language, and needs an RFC that says how it differs from every existing one.
- Removing a state, renaming it or moving it to another domain is not compatible. A change of domain can change which actions run.

### The engine protocol

It has its own version number, because an engine is a separate program. The runtime sends it first, and an engine that answers with a different one is refused.

- Both sides ignore fields that they do not know. New optional fields do not change the number.
- Everything else does: a new kind of message, a new meaning, or a field that becomes required.
- An unknown state stops the engine, and the agent goes on without it. An engine should therefore only use states that its users' version of `muni` knows.

## Why this is safe

None of these rules is part of a proof. A mismatch between versions can make an agent less helpful, but an engine still cannot make it unsafe, and a program is proved again by every compiler that reads it.

## Alternatives

- **One version for everything** is simpler, but each compiler release would then break every engine.
- **Letting programs define states** makes the vocabulary grow faster, but engines could not know what they mean.

## Open questions

- Should a program state the version of the language that it was written for?
- Should the engine be told which states exist, instead of having to know them?
- How long should a renamed part keep its old name?
