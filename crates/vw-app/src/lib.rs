//! VietWord desktop app (L6). [`editor`], [`assistant`] and [`agents`] hold the logic, free of
//! any UI, so it can be tested; [`app`] is the window on top of them, with the page view,
//! ribbon and theme.

pub mod agents;
pub mod app;
pub mod assistant;
pub mod editor;
pub mod files;
mod icons;
mod page;
mod picture;
pub mod printing;
mod theme;
