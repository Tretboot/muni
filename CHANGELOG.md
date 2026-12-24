# Changes

The rules for what may change are in [RFC 0004](rfcs/0004-versions-and-compatibility.md).

## 0.3.0

Language:

- Types and units for heat, electricity, fluids and data, and longer units of time ([RFC 0005](rfcs/0005-quantities-beyond-robots.md)).
- Values are shown in the unit that people use, such as `kWh`.
- **Can break programs:** where `km/h` divided `1km` by a constant called `h`, it is now a unit. The same goes for the other new units with a `/`.

- `team` proves invariants over several agents that act at the same time ([RFC 0007](rfcs/0007-teams.md)).

Standard library: `keep_warm`, `keep_charge` and `keep_level`.

Worlds:

- A world can be a program in any language, over the new [world protocol](spec/world-protocol.md) ([RFC 0006](rfcs/0006-the-world-protocol.md)).
- [`bridges/`](bridges/) has a helper for Python, a simulated room, and a cart in the MuJoCo physics engine.

[`playground/`](playground/) checks and runs programs in a browser.

Intent states and the engine protocol: no changes.

## 0.2.0

Language:

- `part` and `use` share pieces of agents, and `guard` holds back actions that ignore a condition ([RFC 0003](rfcs/0003-parts-and-the-standard-library.md)).
- An agent can have several `fallback` lines, whose reflexes run together.
- **Can break programs:** `part`, `use` and `guard` are reserved words. A program that uses one of them as a name has to rename it.

Standard library: the first seven [parts](spec/standard-library.md).

Intent states and the engine protocol: no changes. The protocol is still version 1.

## 0.1.0

The first version, with intent types, units, the proof core, symbols, the reference runtime and version 1 of the engine protocol.
