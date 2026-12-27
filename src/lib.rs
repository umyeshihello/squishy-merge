//! Squishy Merge: launch soft blobs into a box and merge equal numbers.
//!
//! * [`sim`] holds the physics and the rules and knows nothing about the screen.
//! * [`app`] runs the main loop and switches between the [`screens`].
//! * [`draw`] turns simulation state into pixels.
//! * Everything that touches the operating system sits in [`platform`] and [`storage`].

mod aim;
pub mod app;
mod audio;
mod awards;
pub mod bot;
mod clock;
mod demo;
mod draw;
mod effects;
mod platform;
mod pointer;
mod profile;
mod screens;
mod session;
#[cfg(feature = "showcase")]
pub mod showcase;
pub mod sim;
mod storage;
mod synth;
mod theme;
