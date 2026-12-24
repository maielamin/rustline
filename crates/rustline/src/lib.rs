//! Change spacing in a running GPUI app and save it to the source.
//!
//! Development only. In a release build this crate is empty, so calls to it
//! need `#[cfg(debug_assertions)]`.
#![cfg(debug_assertions)]

mod editor;
mod panel;

pub use editor::{Editor, Error, Place, Token};
pub use panel::{init, show};
