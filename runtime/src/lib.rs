//! Runs proven agents.
//!
//! [`Executor`] only accepts a program whose proofs all succeeded. Each tick it
//! senses the world, asks the intuition layer about cues, and runs the best
//! candidate whose `requires` is true. If there is none, it runs the fallback.

mod executor;
mod external;
mod reference;
mod sim;
mod team;

pub use executor::{Executor, Halt, StartError};
pub use external::{ExternalEngine, ExternalWorld};
pub use reference::ReferenceLayer;
pub use sim::{Disturbance, SimWorld};
pub use team::TeamExecutor;
