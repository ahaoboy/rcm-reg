use clap::{Parser, Subcommand};

/// Switch Windows right-click context menu between Windows 11 (modern)
/// and Windows 10 (classic) styles via registry.
#[derive(Parser)]
#[command(name = "rcm-reg", version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Show the current context menu style
    Status,

    /// Use the classic Windows 10 context menu
    #[command(visible_alias = "win10")]
    Classic {
        /// Restart Windows Explorer after applying the change
        #[arg(short, long)]
        restart: bool,
    },

    /// Restore the default Windows 11 context menu
    #[command(visible_alias = "win11")]
    Modern {
        /// Restart Windows Explorer after applying the change
        #[arg(short, long)]
        restart: bool,
    },

    /// Toggle between classic and modern context menu styles
    Toggle {
        /// Restart Windows Explorer after applying the change
        #[arg(short, long)]
        restart: bool,
    },

    /// Restart Windows Explorer
    #[command(visible_alias = "restart-explorer")]
    Restart,
}
