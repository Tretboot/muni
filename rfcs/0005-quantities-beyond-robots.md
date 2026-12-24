# RFC 0005: Quantities beyond robots

Status: accepted, implemented in version 0.3

## Problem

Muni is meant for every system that acts in the real world. Its quantities were chosen for robots: length, mass, time, angle and what follows from them. A room, a battery, a pump or a server could only be described as a `ratio`, which hides mistakes that units are there to catch.

## Proposal

- Four new kinds of quantity: **temperature**, electric **current**, **energy** and **data**. Power, voltage, flow, pressure and others follow from them. The [language](../spec/language.md#numbers-units-and-types) lists all types and units.
- Longer units of time (`min`, `h`), because a room does not need a tick of 100 ms.
- Values are shown in the unit that people use for them, such as `kWh` or `L`. They are still stored exactly.
- Library parts for a room, a battery and a tank.

### Decisions that are not obvious

- **Energy is not torque.** Physics gives both the same dimension, newton metre and joule. In a program they are never interchangeable, and mixing them up is a real mistake. The price is that mechanical work, force times distance, does not turn into `energy` by itself.
- **There is only degree Celsius.** Kelvin and Fahrenheit have their zero elsewhere, so `20degC + 5degC` could mean two things. Here a temperature difference is written in `degC` as well, and adding it is always meant that way.
- **No money.** A currency changes its value and its number of decimals. A budget can be a `ratio` or a count until there is a better idea.
- **A fallback can aim for the middle.** A tank may be too full or too empty, and one fixed response cannot help in both cases. `x += effort * (middle - x)` can, and it stays linear, so it is proved like everything else.

## Why this is safe

Units are checked before anything is proved, and the proof only sees exact numbers in base units. More kinds of quantity mean that more mistakes are rejected. The prover and the kernel do not change.

## Alternatives

- **Units that a program defines** would cover every field, but two programs could then mean different things by one name.
- **Kelvin inside, Celsius outside** is right for physics formulas, which Muni does not have, and would make every difference ambiguous.

## Open questions

- How should money and counted things be typed?
- Should a rate be written per tick, so that `drift` does not need `* tick`?
