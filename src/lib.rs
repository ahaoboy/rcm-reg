pub mod error;
pub mod menu;
pub mod shell;

#[cfg(feature = "cli")]
pub mod cli;

pub use error::{RcmError, Result};
pub use menu::{ContextMenuStyle, MenuStyle};
pub use shell::{restart_explorer, start_explorer, stop_explorer};
