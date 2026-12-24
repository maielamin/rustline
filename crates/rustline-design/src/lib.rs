//! Rustline's design system, following Google's Material Design 3.
//!
//! Material names every value in three tiers, and this crate keeps them:
//!
//! - `reference`: raw values with no meaning, such as the spacing scale.
//! - `system`: what a value is for, such as a corner shape or a type role.
//! - `component`: the parts of one component, named after its anatomy.
//!
//! Each constant's comment names the Material token it copies. Every size is in pixels.

pub mod component;
pub mod reference;
pub mod system;
