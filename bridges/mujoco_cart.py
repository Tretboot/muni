"""examples/cart.muni with the MuJoCo physics engine.

    pip install mujoco
    muni run examples/cart.muni --simulator "python3 bridges/mujoco_cart.py"

The proof assumes that the cart gets where it wants to be, up to a small error. With
`--load 400` it is too heavy for its motor, and `muni` reports a broken assumption.
"""

import argparse
import random

import mujoco

from muni_world import serve

options = argparse.ArgumentParser()
options.add_argument("--load", type=float, default=0.0, help="what the cart carries, in kg")
options.add_argument("--seed", type=int, default=1)
options = options.parse_args()

MODEL = f"""
<mujoco>
  <option timestep="0.002" integrator="implicitfast"/>
  <worldbody>
    <geom type="plane" size="50 50 1"/>
    <body name="cart" pos="0 0 0.3">
      <joint name="cart" type="slide" axis="1 0 0" damping="5"/>
      <geom name="cart" type="box" size="0.3 0.25 0.2" mass="{20 + options.load}"/>
    </body>
    <body name="person" pos="3 0 0.9">
      <joint name="person" type="slide" axis="1 0 0"/>
      <geom name="person" type="capsule" size="0.2 0.6" mass="70"/>
    </body>
  </worldbody>
  <actuator>
    <position name="wheels" joint="cart" kp="2000" kv="400" forcerange="-150 150"/>
    <velocity name="walk" joint="person" kv="700"/>
  </actuator>
</mujoco>
"""

model = mujoco.MjModel.from_xml_string(MODEL)
data = mujoco.MjData(model)
dice = random.Random(options.seed)
GAP = "distance(self, person)"
tension = 0.2
tick = 1.0


def values():
    mujoco.mj_forward(model, data)
    # The engine measures between the surfaces, not between the centers.
    gap = mujoco.mj_geomDistance(model, data, model.geom("cart").id, model.geom("person").id, 10.0, None)
    return {GAP: max(0.0, gap), "person.tension": tension}


def start(hello):
    global tick
    tick = hello.get("tick") or tick
    return values()


def act(message):
    global tension
    # More distance means driving away from the person, who stands in front.
    data.ctrl[0] = data.qpos[0] - message["expected"].get(GAP, 0.0)
    # Someone who likes the cart a little too much.
    data.ctrl[1] = dice.uniform(-0.45, 0.25)
    for _ in range(round(tick / model.opt.timestep)):
        mujoco.mj_step(model, data)
    now = values()
    tension += 0.3 * (max(0.0, 1.0 - now[GAP] / 2.5) - tension)
    if dice.random() < 0.05:
        tension += 0.6  # something startled them
    tension = min(1.0, tension)
    return {**now, "person.tension": tension}


serve(f"MuJoCo {mujoco.__version__}", start, act)
