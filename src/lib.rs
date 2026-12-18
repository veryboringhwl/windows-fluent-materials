//! Native Windows 11 Fluent backdrop materials for `Windows.UI.Composition`.
//!
//! This crate renders Mica, Mica Alt, and Desktop Acrylic without XAML, WinUI, or
//! a Windows App SDK runtime dependency. It is independent of any specific
//! windowing framework or application schema:
//!
//! - theme-resolved material recipes and fallback colors,
//! - a cached [`MaterialBrushFactory`] that compiles the Direct2D effect graph once
//!   and creates composition brushes bound to the system backdrop sources,
//! - small [`window`] helpers for the required window and composition setup.
//!
//! The materials render their active appearance; see the README for the exact
//! fidelity and behavior notes.

#![deny(missing_docs)]
#![deny(unsafe_code)]

// The `#[implement]` macro for the Direct2D effect COM object expands to unsafe glue.
#[allow(unsafe_code)]
mod effect;
mod material;
#[allow(unsafe_code)]
pub mod window;

pub use effect::MaterialBrushFactory;
pub use material::{AcrylicKind, Material, MaterialRecipe, Rgb, Theme};
pub use windows;
