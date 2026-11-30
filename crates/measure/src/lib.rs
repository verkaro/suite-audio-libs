//! A room measured by a sine sweep played in it and recorded there (moved into the suite from
//! dexter-place's `crates/measure`, 2026-11-29, `VENDORED.md`, for irma-sweep).
//!
//! - [`sweep`]: the sweep, exponential (Farina's), as a function of time ([`Sweep`]), and the
//!   file that's played in a room ([`Plan`]): a tone to set the gain by, then the sweeps.
//! - [`deconvolve`]: the family's one deconvolution ([`Inverse`]), by dividing in the frequency
//!   domain. `as-bench`'s responses are cut from it too.
//! - [`make`]: the IR from a recording of a [`Plan`]: the sweeps found, takes told apart, the
//!   clocks' difference measured and taken out, the sweeps that agree averaged. A [`Take`] holds
//!   its IR **uncut, at its level against the sweep**, with its onset, its cut and its range as
//!   numbers. [`Take::trimmed`] makes the cut, on the way out.
//!
//! No files are read or written here: a recording is its channels, `&[Vec<f32>]`, and its rate.
//! What's written, where, and what's said beside it are the tool's.
//!
//! The same recording, plan and mics make the same bits from the same build. `realfft` chooses a
//! SIMD path when it runs, so bits aren't promised between machines (as `as-bands` says).

pub mod deconvolve;
pub mod make;
pub mod sweep;

pub use deconvolve::{Inverse, band};
pub use make::{Found, Mics, Take, Trimmed, make};
pub use sweep::{Plan, Sweep};

#[cfg(test)]
mod tests;
