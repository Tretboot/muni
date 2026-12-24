use crate::executor::{clamp, within};
use muni_compiler::linear::Var;
use muni_compiler::model::{Agent, Kind};
use muni_compiler::proof::starting_point;
use muni_compiler::Rat;
use muni_interfaces::{Command, World};

/// How the simulated world moves on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disturbance {
    None,
    Random,
    /// Always pushes toward breaking the invariants, as hard as the declared
    /// drift allows.
    Worst,
}

/// A world that behaves exactly as an agent declares: actions have their stated
/// effect, and everything else stays within `drift`.
#[derive(Clone, Debug)]
pub struct SimWorld {
    senses: Vec<Sense>,
    disturbance: Disturbance,
    rng: u64,
}

#[derive(Clone, Debug)]
struct Sense {
    name: String,
    value: Rat,
    range: (Rat, Rat),
    drift: Option<Rat>,
    /// The direction that is bad for the invariants: -1, 0 or 1.
    bad: i64,
}

impl SimWorld {
    /// Starts from values that satisfy the agent's start conditions.
    pub fn new(agent: &Agent, disturbance: Disturbance, seed: u64) -> Option<SimWorld> {
        let start = starting_point(agent)?;
        let mut senses = vec![];
        for (i, q) in agent.quantities.iter().enumerate() {
            let (Kind::Sense { drift }, Some(range)) = (&q.kind, q.range) else { continue };
            let push: i64 = (agent.asserts.iter())
                .filter_map(|a| a.claim.atom.expr.terms.get(&Var::Now(i)))
                .map(|k| if k.is_pos() { -1 } else { 1 })
                .sum();
            senses.push(Sense { name: q.name.clone(), value: start[i], range, drift: *drift, bad: push.signum() });
        }
        // Spread the seed's bits, and never start the generator at zero.
        let rng = seed.wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        Some(SimWorld { senses, disturbance, rng })
    }

    /// Overrides a sensed value. False if there is no such quantity.
    pub fn set(&mut self, name: &str, value: Rat) -> bool {
        let found = self.senses.iter_mut().find(|s| s.name == name);
        found.map(|s| s.value = value).is_some()
    }

    /// A number from -100 to 100.
    fn percent(&mut self) -> i64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        ((self.rng >> 16) % 201) as i64 - 100
    }
}

/// Instruments have a last digit. Without one, an effect such as `x += (a - x) / 10`
/// would need more digits every tick. Picks a value with nine decimals next to `v`
/// that is still between `lo` and `hi`, or `v` itself if there is none.
fn measured(v: Rat, lo: Rat, hi: Rat) -> Rat {
    const DIGITS: i128 = 1_000_000_000;
    let floor = v.numer().div_euclid(v.denom()).checked_mul(DIGITS).and_then(|whole| {
        let rest = v.numer().rem_euclid(v.denom()).checked_mul(DIGITS)? / v.denom();
        whole.checked_add(rest)
    });
    let Some(floor) = floor else { return v };
    [floor, floor + 1].into_iter().filter_map(|n| Rat::new(n, DIGITS)).find(|r| within(*r, (lo, hi))).unwrap_or(v)
}

impl World for SimWorld {
    fn sense(&mut self, quantity: &str) -> Option<Rat> {
        self.senses.iter().find(|s| s.name == quantity).map(|s| s.value)
    }

    fn act(&mut self, command: &Command) {
        for i in 0..self.senses.len() {
            let random = self.percent();
            let s = &self.senses[i];
            let push = match (self.disturbance, s.bad) {
                (Disturbance::None, _) => 0,
                (Disturbance::Worst, bad) if bad != 0 => bad * 100,
                _ => random,
            };
            let share = Rat::new(push as i128, 100).unwrap_or(Rat::ZERO);
            let effect = command.expected.iter().find(|e| e.0 == s.name).map_or(Rat::ZERO, |e| e.1);
            let next = match s.drift {
                Some(d) => (|| {
                    let moved = s.value.add(effect)?;
                    let next = moved.add(d.mul(share)?)?;
                    Some(measured(next, moved.sub(d)?, moved.add(d)?))
                })(),
                // It can jump, so land anywhere in the range.
                None if self.disturbance == Disturbance::None => Some(s.value),
                None => (|| {
                    let (lo, hi) = s.range;
                    lo.add(hi.sub(lo)?.mul(share.add(Rat::ONE)?.div(Rat::int(2))?)?)
                })(),
            };
            if let Some(v) = next.and_then(|v| clamp(v, s.range)) {
                self.senses[i].value = v;
            }
        }
    }
}
