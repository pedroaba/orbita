//! DriX: cloud explorer presentation, with an opt-in, in-memory demonstration.
mod catalog;
mod onedrive;
mod state;
mod ui;
mod window;
pub(crate) use window::{OpenDrives, enabled, init, open, set_enabled};
