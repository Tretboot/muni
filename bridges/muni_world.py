"""Lets a Python program be the world of a Muni agent.

    muni run room.muni --simulator "python3 room.py"

The messages are described in spec/world-protocol.md. This needs nothing but Python 3.
"""

import json
import sys


def serve(name, start, act):
    """Talks to `muni` until it is done.

    start(hello) returns the first values, as {"office.temperature": 21.0}.
    act(message) carries out one action, lets one tick pass and returns the new values.
    A value that is left out is a sensor that failed.
    """
    # Whatever else is printed must not end up between the messages.
    out, sys.stdout = sys.stdout, sys.stderr

    def send(message):
        out.write(json.dumps(message) + "\n")
        out.flush()

    for line in sys.stdin:
        message = json.loads(line)
        try:
            if message["type"] == "hello":
                if message["protocol"] != 1:
                    raise ValueError("this program speaks version 1 of the world protocol")
                send({"type": "hello", "protocol": 1, "name": name, "values": start(message)})
            elif message["type"] == "act":
                send({"type": "values", "id": message["id"], "values": act(message)})
            else:
                raise ValueError(f"unknown message {message['type']}")
        except Exception as e:
            send({"type": "error", "message": f"{type(e).__name__}: {e}"})
            raise
