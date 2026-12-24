# Changes

The rules for what may change are in [RFC 0004](rfcs/0004-versions-and-compatibility.md).

## 0.2.0

Language:

- `part` and `use` share pieces of agents, and `guard` holds back actions that ignore a condition ([RFC 0003](rfcs/0003-parts-and-the-standard-library.md)).
- An agent can have several `fallback` lines, whose reflexes run together.
- **Can break programs:** `part`, `use` and `guard` are reserved words. A program that uses one of them as a name has to rename it.

Standard library: the first seven [parts](spec/standard-library.md).

Intent states and the engine protocol: no changes. The protocol is still version 1.

## 0.1.0

The first version, with intent types, units, the proof core, symbols, the reference runtime and version 1 of the engine protocol.
