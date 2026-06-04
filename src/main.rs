mod config;
mod filewait;
mod keyboard;

use crate::config::{Config, ConfigError};
use crate::filewait::wait_for_file;
use crate::keyboard::monitor_device;
use clap::Parser;
use evdev::Device;
use std::fmt::Debug;
use std::io;
use std::path::Path;
use tracing::error;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
/// Translate key presses from an evdev device to commands.
struct Args {
    /// Be more verbose.
    #[arg(short, long)]
    verbose: bool,
    /// The configuration file to use.
    config: String
}

#[tokio::main]
async fn main() {
    let args: Args = Args::parse();

    let level = if args.verbose {
        tracing::level_filters::LevelFilter::DEBUG
    } else {
        tracing::level_filters::LevelFilter::INFO
    };
    tracing_subscriber::fmt()
        .with_writer(io::stderr)
        .with_env_filter(tracing_subscriber::EnvFilter::builder()
            .with_default_directive(level.into())
            .from_env_lossy())
        .init();

    let config: Config = match Config::load(args.config.as_ref()) {
        Ok(value) => value,
        Err(ConfigError::IO(err)) => {
            error!("Failed to open configuration file: {:?}", err);
            std::process::exit(1);
        }
        Err(ConfigError::Serde(err)) => {
            error!("Failed to parse configuration file: {:?}", err);
            std::process::exit(1);
        }
    };

    loop {
        match run(&config).await {
            Ok(_) => {}
            Err(err) => {
                show_error(&config, err).await;
                std::process::exit(1);
            }
        }
    }
}

#[derive(Debug)]
enum Error {
    FileWait(notify::Error),
    DevOpen(io::Error),
    DevGrab(io::Error),
    Monitor(io::Error)
}

async fn run(config: &Config) -> Result<(), Error> {
    let path: &Path = config.device.as_ref();
    wait_for_file(path).await.map_err(Error::FileWait)?;
    let mut device: Device = Device::open(path).map_err(Error::DevOpen)?;
    device.grab().map_err(Error::DevGrab)?;
    monitor_device(config, device).await.map_err(Error::Monitor)?;
    Ok(())
}

async fn show_error(config: &Config, error: Error) {
    fn show(actual_err: &dyn Debug, msg: String) {
        error!("Encountered an error {}: {:?}", msg, actual_err);
    }

    match error {
        Error::FileWait(err) => show(&err, format!("while waiting for device {}", config.device)),
        Error::DevOpen(err) => show(&err, format!("while opening device {}", config.device)),
        Error::DevGrab(err) => show(&err, format!("while requesting exclusive access to device {}", config.device)),
        Error::Monitor(err) => show(&err, format!("while monitoring key events from device {}", config.device))
    };
}
