# RFC 0006: The world protocol

Status: accepted, implemented in version 0.3

## Problem

Until now the only world without writing Rust was the built-in one, which behaves exactly as an agent declares. It can show that a program is useful. It cannot show that the declarations are true, and those are what a proof depends on.

## Proposal

A world can be a separate program that exchanges JSON lines with the runtime, as intuition engines already do. The runtime sends an action, the world lets one tick pass and answers with what is sensed. The messages are in [the specification](../spec/world-protocol.md).

### Decisions

- **One question per tick.** The action goes out and the new values come back in the same exchange, so the two sides cannot disagree about which moment a value belongs to.
- **Units that people use.** Values cross in degC, kWh or L, and the greeting names the unit. Inside the runtime they are exact numbers in base units.
- **The declared effect is sent along.** A simulator of a room does not need to know what every action means. It needs to know how much heat is wanted.
- **A failure is a failed sensor.** If the world stops answering, every reading is missing. The runtime already knows what to do then: hold back every suggestion, run the fallback and say so.
- **It has its own version number**, under the same rules as the engine protocol.

## Why this is safe

The world is outside the proof, as it always was. Each reading is checked against the declared ranges and drifts before it is used. A world that lies can make the agent wrong about reality, but so can a broken sensor, and no protocol can prevent that.

## Alternatives

- **Shared memory or a network protocol** is faster. A tick of a few milliseconds is enough for now, and lines of text can be read by people.
- **Bindings to one simulator** would serve only those who use it.
- **ROS messages** fit robots, but not rooms or batteries. A bridge can translate.

## Open questions

- How should several agents share one world?
- Should the world say how accurate its values are, so that the runtime can compare that with `drift`?
