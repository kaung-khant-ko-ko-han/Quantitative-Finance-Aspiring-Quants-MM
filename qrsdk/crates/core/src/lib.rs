//! QRSDK Core — Domain types, traits, and foundational abstractions.
//! All other crates depend on this.

pub mod types;
pub mod traits;
pub mod error;
pub mod market;
pub mod time;

pub use types::*;
pub use traits::*;
pub use error::*;
