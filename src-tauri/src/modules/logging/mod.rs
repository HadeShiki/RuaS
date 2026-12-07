use crate::core::{AppError, Result};
use crate::core::config::LogLevel;
use tracing::{Level, info};
use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter, Layer};
use tracing_appender::{rolling, non_blocking};
use std::path::PathBuf;
use std::sync::Once;
use tauri::Manager;

static INIT: Once = Once::new();

pub fn init_logging(app_handle: &tauri::AppHandle, log_level: LogLevel) -> Result<()> {
    INIT.call_once(|| {
        let log_dir = get_log_dir(app_handle).expect("Failed to get log directory");
        std::fs::create_dir_all(&log_dir).expect("Failed to create log directory");

        let file_appender = rolling::daily(log_dir, "ruas.log");
        let (non_blocking, guard) = non_blocking(file_appender);
        // keep the guard alive for the lifetime of the process so the file writer is not dropped
        std::mem::forget(guard);

        let env_filter = EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| EnvFilter::new(log_level_to_filter(log_level)));

        let file_layer = fmt::layer()
            .with_writer(non_blocking)
            .with_ansi(false)
            .json()
            .with_filter(env_filter.clone());

        let console_layer = fmt::layer()
            .with_writer(std::io::stdout)
            .with_ansi(true)
            .with_filter(env_filter);

        let _ = tracing_subscriber::registry()
            .with(file_layer)
            .with(console_layer)
            .try_init();

        info!("Logging initialized");
    });

    Ok(())
}

fn log_level_to_filter(level: LogLevel) -> String {
    match level {
        LogLevel::Trace => "trace",
        LogLevel::Debug => "debug",
        LogLevel::Info => "info",
        LogLevel::Warn => "warn",
        LogLevel::Error => "error",
    }.to_string()
}

fn get_log_dir(app_handle: &tauri::AppHandle) -> Result<PathBuf> {
    let app_dir = app_handle
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(app_dir.join("logs"))
}

pub fn set_log_level(level: LogLevel) {
    // Runtime log level changes require re-initializing the subscriber
    // For now, this is a placeholder for future implementation
    tracing::info!("Log level change requested: {:?}", level);
}