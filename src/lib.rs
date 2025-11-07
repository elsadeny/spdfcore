mod frb_generated; /* AUTO INJECTED BY flutter_rust_bridge. This line may not be accurate, and you can change it according to your needs. */
// SmartPDF Rust FFI Library
// Provides advanced PDF manipulation capabilities to Flutter applications

pub mod error;
pub mod ffi;     // Main FFI interface - all extern C functions here
pub mod types;
pub mod core;    // Internal core functions
pub mod merge;  // Real merge implementation

// Re-export only the FFI interface
pub use ffi::*;