//! VietWord desktop app (L6). [`editor`] holds the editing logic, free of any UI, so it can be
//! tested; [`app`] is the window on top of it, with the page view, ribbon and theme.

pub mod app;
pub mod editor;
mod icons;
mod page;
mod theme;
