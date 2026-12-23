//! The WebAssembly component: SolidCraft's `command-plugin` world (craft:plugin@0.2.0) bound to
//! BodyPaint's two entries.

wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

use crate::paint;
use craft::plugin::types::{FieldFailure, PluginError};
use craft::plugin::{commands, design_state};
use exports::craft::plugin::entry::Guest;
use serde_json::Value;

struct SolidCraft;

impl paint::Host for SolidCraft {
    type Error = PluginError;
    fn run(&mut self, command: &str, args: Value) -> Result<Value, PluginError> {
        let reply = commands::run(command, &args.to_string())?;
        serde_json::from_str(&reply).map_err(|e| PluginError::Trap(format!("{command}: {e}")))
    }
    fn seed(&mut self) -> Result<String, PluginError> {
        design_state::get_token()
    }
    fn refuse(&self, why: &str) -> PluginError {
        PluginError::InvalidInput(FieldFailure { field: "selection".into(), reason: why.into() })
    }
}

struct Plugin;

impl Guest for Plugin {
    fn execute(entry: String, _params: String) -> Result<String, PluginError> {
        let done = match entry.as_str() {
            "randomize" => paint::randomize(&mut SolidCraft),
            "remove" => paint::remove(&mut SolidCraft),
            _ => Err(PluginError::InvalidInput(FieldFailure { field: "entry".into(), reason: format!("no entry `{entry}`") })),
        }?;
        Ok(done.to_string())
    }
}

export!(Plugin);
