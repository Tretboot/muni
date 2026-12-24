# Bridges

Programs that are the world of a Muni agent. They speak the [world protocol](../spec/world-protocol.md).

| File | Contents |
| :--- | :--- |
| [`muni_world.py`](muni_world.py) | A helper of a few lines for Python. Copy it next to your own simulator |
| [`room.py`](room.py) | A room with thick walls and people in it, for [`examples/room.muni`](../examples/room.muni) |
| [`mujoco_cart.py`](mujoco_cart.py) | A cart with weight and a limited motor in the [MuJoCo](https://mujoco.org) physics engine, for [`examples/cart.muni`](../examples/cart.muni) |

From the root of this repository:

```bash
muni run examples/room.muni --simulator "python3 bridges/room.py"
```

```bash
pip install mujoco
```

```bash
muni run examples/cart.muni --simulator "python3 bridges/mujoco_cart.py"
```

Both can break the assumptions of their program on purpose, with `--outside -25` and `--load 400`. The runtime notices, reports it and runs the fallback.
