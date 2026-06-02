fn main() {
    #[cfg(feature = "cli")]
    {
        if let Err(error) = run() {
            eprintln!("Error: {error}");
            std::process::exit(1);
        }
    }
    #[cfg(not(feature = "cli"))]
    {
        eprintln!("This binary requires the 'cli' feature.");
        eprintln!("Build with: cargo build --features cli");
        std::process::exit(1);
    }
}

#[cfg(feature = "cli")]
fn run() -> rcm_reg::Result<()> {
    use clap::Parser;
    use rcm_reg::cli::Cli;
    use rcm_reg::{MenuStyle, restart_explorer};
    use std::time::Duration;

    let cli = Cli::parse();

    match cli.command {
        rcm_reg::cli::Command::Status => {
            println!("Current context menu style: {}", MenuStyle::current());
        }
        rcm_reg::cli::Command::Classic { restart } => {
            MenuStyle::Classic.set()?;
            println!("Context menu style changed to Classic.");
            restart_if_requested(restart)?;
        }
        rcm_reg::cli::Command::Modern { restart } => {
            MenuStyle::Windows11.set()?;
            println!("Context menu style changed to Windows 11.");
            restart_if_requested(restart)?;
        }
        rcm_reg::cli::Command::Toggle { restart } => {
            let next_style = MenuStyle::current().toggled();
            next_style.set()?;
            println!("Context menu style changed to {next_style}.");
            restart_if_requested(restart)?;
        }
        rcm_reg::cli::Command::Restart => {
            restart_explorer(Duration::from_secs(3))?;
            println!("Explorer restarted.");
        }
    }

    Ok(())
}

#[cfg(feature = "cli")]
fn restart_if_requested(restart: bool) -> rcm_reg::Result<()> {
    use rcm_reg::restart_explorer;
    use std::time::Duration;

    if restart {
        restart_explorer(Duration::from_secs(3))?;
        println!("Explorer restarted.");
    } else {
        println!("Restart Explorer to apply the change, or run `rcm-reg restart`.");
    }

    Ok(())
}
