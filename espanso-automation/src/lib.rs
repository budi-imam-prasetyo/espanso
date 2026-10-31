//! Explicitly invoked automation. This crate never captures global keyboard input.
pub mod model;
#[cfg(feature = "runtime")]
pub mod portal;
#[cfg(feature = "runtime")]
pub mod runtime;
#[cfg(all(feature = "runtime", not(feature = "wayland")))]
pub mod x11;

pub use model::{Action, Document, Key, Plan};
#[cfg(feature = "runtime")]
pub use runtime::{Backend, Cancellation, Runner};
