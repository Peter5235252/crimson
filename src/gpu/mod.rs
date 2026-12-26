#[cfg(target_os = "windows")]
pub mod d3d12;
#[cfg(target_os = "macos")]
pub mod metal;
#[cfg(target_os = "linux")]
pub mod vulkan;

#[cfg(target_os = "windows")]
pub use d3d12::HostD3d12 as HostGpu;
#[cfg(target_os = "macos")]
pub use metal::HostMetal as HostGpu;
#[cfg(target_os = "linux")]
pub use vulkan::HostVk as HostGpu;
