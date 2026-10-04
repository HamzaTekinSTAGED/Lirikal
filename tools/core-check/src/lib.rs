//! A GTK-independent harness for the native matching and LRC modules.
//!
//! The desktop crate depends on Linux GUI libraries before Rust reaches unit-test compilation.
//! Reusing the production source here lets CI exercise the core on minimal machines too.

#[path = "../../../apps/desktop/src-tauri/src/lrc.rs"]
pub mod lrc;
#[path = "../../../apps/desktop/src-tauri/src/matching.rs"]
pub mod matching;
#[path = "../../../apps/desktop/src-tauri/src/models.rs"]
pub mod models;
