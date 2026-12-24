//! The world protocol, version 1: one JSON object per line over stdin/stdout.
//!
//! ```text
//! runtime: {"type":"hello","protocol":1,"agent":"Room","tick":600,"senses":[
//!           {"name":"office.temperature","unit":"degC","low":-30,"high":60}]}
//! world:   {"type":"hello","protocol":1,"name":"my-simulator","values":{"office.temperature":21}}
//! runtime: {"type":"act","id":1,"action":"warm","args":{"by":0.5},"expected":{"office.temperature":0.5}}
//! world:   {"type":"values","id":1,"values":{"office.temperature":21.4}}
//! ```
//!
//! The world carries out the action, lets one tick pass, and answers with what is
//! sensed then. Values are in the unit that `hello` names.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WorldRequest {
    Hello {
        protocol: u32,
        agent: String,
        /// The length of a tick in seconds, if the agent declares one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tick: Option<f64>,
        senses: Vec<Sensor>,
    },
    Act {
        id: u64,
        action: String,
        args: BTreeMap<String, f64>,
        /// How the action is declared to change what is sensed.
        expected: BTreeMap<String, f64>,
    },
}

/// A quantity that the agent senses.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sensor {
    pub name: String,
    /// Empty for a ratio.
    pub unit: String,
    pub low: f64,
    pub high: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WorldResponse {
    Hello { protocol: u32, name: String, values: BTreeMap<String, f64> },
    Values { id: u64, values: BTreeMap<String, f64> },
    Error { message: String },
}
