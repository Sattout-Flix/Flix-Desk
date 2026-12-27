//! Flix Desk's own window, drawn by itself: the settings page as the browser
//! drew it, from the same sheet, without a browser. Skia paints, Taffy lays out.
pub mod anim;
pub mod css;
pub mod dom;
mod dots;
pub mod style;
pub mod values;
pub mod layout;
pub mod text;
pub mod paint;
pub mod keep;
pub mod scene;
pub mod host;
pub mod panel;
pub mod words;
pub mod controls;
pub mod pages;
pub mod calendar;
pub mod glass;
pub mod desk;
pub mod dock;
pub mod control;
pub mod notch;
pub mod mishmish;
pub mod picker;
pub mod net;
pub mod dropper;
pub mod program;
pub mod news;
pub mod files;
pub mod tip;
pub mod app;
#[cfg(test)]
mod odd;
