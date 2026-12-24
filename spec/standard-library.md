# The standard library, version 0.2

These parts come with the compiler. `use` copies one into an agent, and the whole agent is proved afterwards, so a part cannot weaken a proof. [RFC 0003](../rfcs/0003-parts-and-the-standard-library.md) explains the design.

```muni
agent Companion {
  state: observed.seeing
  intent: aligned.careful
  tick: 100ms

  use std.space.keep_distance(other = human, nearest = 0.8m)
  use std.space.approach(other = human, nearest = 0.8m)
}
```

[`examples/companion.muni`](../examples/companion.muni) is a larger example, and the source is in [`compiler/std/`](../compiler/std/).

| Part | What it promises | Actions |
| :--- | :--- | :--- |
| `std.space.keep_distance` | Nobody is nearer than `nearest` | `give_space`, `stay` |
| `std.space.approach` | Nothing new. It comes closer, up to `comfortable` | `come_closer` |
| `std.people.notice_stress` | Nothing new. It suggests `give_space` for someone who is tense | none |
| `std.motion.slow_near` | The speed limit is low while someone is within `near` | `take_time`, `hurry` |
| `std.motion.soft_arm` | The arm never pushes harder than `strongest` | `support` |
| `std.touch.soft_hold` | The grip never presses harder than `strongest` | `hold` |
| `std.signal.soft_light` | The light never gets brighter than `brightest` | `glow` |

## Parameters

| Part | Parameters and their defaults |
| :--- | :--- |
| `keep_distance` | `other`, `nearest` 0.8m, `closing_speed` 1.5m/s, `reach` 5m, `stride` 0.4m |
| `approach` | `other`, `nearest` 0.8m, `closing_speed` 1.5m/s, `comfortable` 2m, `stride` 0.3m |
| `notice_stress` | `other`, `change` 10%, `relaxed` 30%, `alarmed` 70% |
| `slow_near` | `other`, `near` 1.5m, `slow` 0.3m/s, `top` 1m/s, `closing_speed` 1.5m/s |
| `soft_arm` | `strongest` 12Nm |
| `soft_hold` | `strongest` 5N |
| `soft_light` | `brightest` 60% |

`other` is a name such as `human` or `person.hand`. **The defaults are examples and not safety advice.** Which distance, speed or force is safe depends on your robot and the people around it.

## Putting parts together

- The parts of `std.space`, and `slow_near`, need `tick`.
- `approach`, `notice_stress` and `slow_near` need `keep_distance`, with the same `other`.
- Give the same value to parameters that have the same name. If numbers do not fit together, the program is rejected.
- `keep_distance` and `slow_near` bring their own `fallback`. `soft_arm`, `soft_hold` and `soft_light` do not, because whether letting go is safe depends on what the agent holds. If you use one of them alone, name the fallback yourself.
- The order of the `use` lines matters. Rules with plain conditions are fully certain, and between those the first one wins. Put `notice_stress` before `approach`, or the agent will come closer to someone who is tense.
- Only `approach` and `notice_stress` suggest actions. The other parts say what is possible, and your own `perceive` rules decide when. While nothing is suggested, the fallback runs, so an agent with `keep_distance` alone keeps stepping back.
- Your own actions have to respect the parts. If one changes `distance(self, human)`, it needs a `requires`. If it does not, the part's `guard` holds it back when there is too little room.

## Quantities

A world or a robot has to supply the sensed ones and carry out the others.

| Quantity | Type | From |
| :--- | :--- | :--- |
| `distance(self, other)` | sensed length | `keep_distance` |
| `other.stress` | sensed ratio | `notice_stress` |
| `speed.limit` | speed | `slow_near` |
| `arm.torque` | torque | `soft_arm` |
| `grip.force` | force | `soft_hold` |
| `light.level` | ratio | `soft_light` |

`slow_near` proves the value of `speed.limit`. The robot has to obey it.
