"""A room with thick walls, for examples/room.muni.

    muni run examples/room.muni --simulator "python3 bridges/room.py --outside 5"

The program assumes that the temperature moves by at most 0.3 degC in ten minutes
by itself. That is true on a mild day. Try `--outside -25`, and the assumption
breaks: `muni` says so, instead of trusting the proof.
"""

import argparse
import random

from muni_world import serve

options = argparse.ArgumentParser()
options.add_argument("--outside", type=float, default=5.0, help="temperature outside in degC")
options.add_argument("--seed", type=int, default=1)
options = options.parse_args()

HEAT_LOSS = 150.0  # W per degC between inside and outside
HEAT_STORED = 6.0e6  # J per degC, mostly in the walls
STEP = 10.0  # seconds

dice = random.Random(options.seed)
room = {"office.temperature": 21.0, "people.discomfort": 0.2}
tick = 600.0


def start(hello):
    global tick
    tick = hello.get("tick") or tick
    return room


def act(message):
    # The heating is told by how much the room should change, and spreads it over the tick.
    heating = message["expected"].get("office.temperature", 0.0) * HEAT_STORED / tick
    people = 100.0 * dice.randint(0, 4)
    for _ in range(round(tick / STEP)):
        loss = HEAT_LOSS * (room["office.temperature"] - options.outside)
        room["office.temperature"] += (heating + people - loss) * STEP / HEAT_STORED
    # People slowly notice what the room is like.
    feels = min(1.0, abs(room["office.temperature"] - 21.5) / 4)
    room["people.discomfort"] += 0.2 * (feels - room["people.discomfort"]) + dice.uniform(-0.03, 0.03)
    room["people.discomfort"] = min(1.0, max(0.0, room["people.discomfort"]))
    return room


serve("room", start, act)
