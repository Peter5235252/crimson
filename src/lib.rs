#![deny(unsafe_op_in_unsafe_fn)]
#![allow(clippy::too_many_arguments)]
#[forbid(unsafe_code)]
pub mod app;
#[forbid(unsafe_code)]
pub mod config;
#[forbid(unsafe_code)]
pub mod d12_types;
pub mod ffi;
pub mod gpu;
pub mod host;
pub mod pty;
#[forbid(unsafe_code)]
pub mod session;
#[forbid(unsafe_code)]
pub mod shaders;
#[forbid(unsafe_code)]
pub mod theme;
#[forbid(unsafe_code)]
pub mod util;
#[forbid(unsafe_code)]
pub mod vk_types;
#[forbid(unsafe_code)]
pub mod vt;

#[cfg(test)]
mod tests;
