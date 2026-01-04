//! Telem UI - Desktop Chat Client with System Telemetry
//!
//! A Tauri-based desktop application featuring:
//! - Two-pane chat interface (message display + text entry)
//! - Background CPU/memory monitoring every 10 seconds
//! - Non-blocking telemetry display
//! - Local message transport via Tauri events
//! - Structured logging for all actions

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod telemetry;
mod transport;

use std::sync::Arc;

use tracing::info;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

use telemetry::{get_telemetry, start_telemetry_task, TelemetryMonitor};
use transport::{clear_messages, get_messages, send_message, send_system_message, MessageStore};

/// Initialize structured logging
fn init_logging() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,telem_ui=debug"));

    tracing_subscriber::registry()
        .with(filter)
        .with(
            fmt::layer()
                .with_target(true)
                .with_level(true)
                .with_thread_ids(false)
                .compact(),
        )
        .init();

    info!("Logging initialized");
}

fn main() {
    // Initialize logging first
    init_logging();

    info!("Starting Telem UI application");

    // Create shared state
    let telemetry_monitor = Arc::new(TelemetryMonitor::new());
    let message_store = Arc::new(MessageStore::new());

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(telemetry_monitor.clone())
        .manage(message_store.clone())
        .invoke_handler(tauri::generate_handler![
            send_message,
            get_messages,
            clear_messages,
            get_telemetry,
        ])
        .setup(move |app| {
            let app_handle = app.handle().clone();
            let monitor = telemetry_monitor.clone();
            let store = message_store.clone();

            // Set app handle for message store
            let store_clone = store.clone();
            let handle_clone = app_handle.clone();
            tauri::async_runtime::spawn(async move {
                store_clone.set_app_handle(handle_clone).await;
            });

            // Send welcome message
            let store_for_welcome = store.clone();
            tauri::async_runtime::spawn(async move {
                send_system_message(
                    &store_for_welcome,
                    "Welcome to Telem UI! System telemetry updates every 10 seconds.".to_string(),
                )
                .await;
            });

            // Start telemetry background task
            tauri::async_runtime::spawn(async move {
                start_telemetry_task(app_handle, monitor).await;
            });

            info!("Application setup complete");
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Failed to run Tauri application");
}
