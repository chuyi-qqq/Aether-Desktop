// Modified by Aether Desktop contributors on 2026-12-31, based on Smooth 0.6.0.
//! Everything the shell decides without asking Windows. All of it is unit-tested.
pub mod bubble;
pub mod calc;
pub mod codes;
pub mod completion;
pub mod config;
pub mod date;
pub mod edit;
pub mod feeds;
pub mod i18n;
pub mod ics;
pub mod layout;
pub mod looks;
pub mod quick_tools;
pub mod quickadd;
pub mod removal;
pub mod search;
pub mod stash;
pub mod store;
pub mod tasks;
pub mod toast;
pub mod tray_menu;
pub mod usage;

pub use smooth_shapes::{color, geom, rect, Rect};

/// The one place the product name lives.
pub const APP: &str = "Aether Desktop";
