use anyhow::{Result, ensure};
use blackbox_linux::daemon::Daemon;
use blackbox_linux_common::{environment::Env, logger::initialize_logger};
use clap::{Parser, Subcommand};
use log::{error, info};
use nix::unistd::geteuid;
use std::process::ExitCode;

/// Blackbox linux - your friendly monitoring and optmization tool
/// TODO: Update with capabilites, for release 1.0 -- Roadmap step 7
#[derive(Parser, Debug)]
#[command(version, about, long_about, verbatim_doc_comment)]
struct Commands {
    /// Run in debug mode, will log much more to the overall system
    /// TODO: run whatever in debug mode
    #[arg(name = "debug", long, verbatim_doc_comment)]
    bpf_debug: bool,

    #[command(subcommand)]
    command_group: RunMode,
}

//#[group(required = true, multiple = false)]
//#[command(next_help_heading = "Run Modes")]
#[derive(Debug, Subcommand)]
#[command(verbatim_doc_comment)]
enum RunMode {
    /// initialize Blackbox daemon, you probably want this to live with the systemd template
    #[command(verbatim_doc_comment)]
    Daemon,

    /// Check daemon health
    /// TODO: Add information about whats checked about the running daemon
    DaemonHealth,

    /// Check kernel compatibility with settings from .env
    /// TODO: check information about kernel requirements and give a structured list back with feedback
    KernelCheck,

    /// Check no system settings preventing the cli or daemon from running optmizallyy
    /// TODO: Implement
    SystemCheck,
}

#[tokio::main]
async fn main() -> ExitCode {
    let args = Commands::parse();
    let env = Env::load(args.bpf_debug).expect("Unable to load environment variables aborting");

    initialize_logger(&env.log_level).expect("Unable to boot logger aborting");
    // TODO: load settings
    // TODO: Use debug var in settings
    // TODO: Initialize logger

    info!("Hello, world!. {:?}", args);

    let exit = match args.command_group {
        RunMode::Daemon => Daemon::new().run().await,
        RunMode::DaemonHealth => {
            todo!("Implement Daemon health check")
        }
        RunMode::KernelCheck => {
            todo!("Implement Kernel check")
        }
        RunMode::SystemCheck => {
            todo!("Implement System check")
        }
    };

    match exit {
        Ok(exit) => ExitCode::from(exit),
        Err(err) => {
            error!(
                "Exited unintentional with code/error: {} and command: {:?}",
                err, args
            );
            ExitCode::FAILURE
        }
    }
}

fn preflight_check() -> Result<()> {
    ensure!(geteuid().is_root(), "ebpf needs root privileges to run");

    Ok(())
}
