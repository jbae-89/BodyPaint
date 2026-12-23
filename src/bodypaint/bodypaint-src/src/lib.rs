//! BodyPaint: a random colour for every selected body in SolidCraft, and back.
//!
//! - [`paint`]: the two commands, over whatever runs SolidCraft's commands
//! - [`color`]: vivid colours, as far apart as possible
//! - `wasm`: the component glue

pub mod color;
pub mod paint;

#[cfg(any(target_arch = "wasm32", feature = "check-wit"))]
mod wasm;
