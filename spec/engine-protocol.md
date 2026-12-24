# Engine protocol, version 1

An intuition engine is a program that reads questions from its standard input and writes answers to its standard output. Each message is one JSON object on one line.

```bash
muni run program.muni --engine "my-engine --option"
```

## Messages

The runtime greets the engine once:

```json
{"type":"hello","protocol":1}
{"type":"hello","protocol":1,"name":"my-engine 0.1"}
```

Then it asks one question at a time, and the answer repeats its `id`:

```json
{"type":"read","id":1,"tick":0,"signal":"human.stress","level":0.3,"cue":"subtle hesitation","state":"observed.seeing","intent":"aligned.careful"}
{"type":"reading","id":1,"degree":0.9,"intensity":0.3,"state":"aligned.gentle"}
```

| Field | Meaning |
| :--- | :--- |
| `level` | The sensed value, scaled so that its declared range is 0 to 1 |
| `signal` | The name of the sensed quantity. In a team the member comes first, as in `left.human.stress` |
| `cue` | The phrase from the program, in any language |
| `state`, `intent` | What the agent declares about itself |
| `degree` | How well the signal matches the cue, from 0 to 1 |
| `intensity` | How strong the response should be, from 0 to 1 |
| answer's `state` | One of the states that `muni intents` lists. A `risk` state holds back everything but reflexes for this tick |

An engine without an opinion answers `{"type":"none","id":1}`. If something is wrong it answers `{"type":"error","message":"..."}`, which stops it.

## Rules

- An engine that exits, sends something else, or takes longer than the limit is stopped. The agent continues without it.
- Fields that are not listed here may be added later, so ignore the ones you do not know.
- New optional fields do not change the version of the protocol. Everything else does ([RFC 0004](../rfcs/0004-versions-and-compatibility.md)).
- An engine may keep state between questions. `tick` tells it when time has passed.
- Write diagnostics to standard error.

In Rust, implement `IntuitionLayer` from [`interfaces/`](../interfaces/) and call `protocol::serve`.
