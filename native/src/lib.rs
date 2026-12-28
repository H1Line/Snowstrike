//! Standalone Snowstrike simulation. Rendering and wall-clock time live in the client.

pub mod arena;
pub mod bots;
mod collision;
pub mod movement;
pub mod player;
pub mod simulation;
pub mod throws;
pub mod training;
pub mod view;

pub const HZ: u32 = 60;
pub const DT: f64 = 1.0 / HZ as f64;
