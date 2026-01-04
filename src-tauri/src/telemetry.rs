//! System Telemetry Module
//!
//! Monitors CPU and memory usage every 10 seconds and emits events to the frontend.

use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;
use sysinfo::System;
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex;
use tokio::time::interval;
use tracing::{debug, info, instrument};

/// Telemetry data sent to the frontend
#[derive(Debug, Clone, Serialize)]
pub struct TelemetryData {
    /// CPU usage percentage (0-100)
    pub cpu_usage: f32,
    /// Memory used in bytes
    pub memory_used: u64,
    /// Total memory in bytes
    pub memory_total: u64,
    /// Memory usage percentage (0-100)
    pub memory_percent: f32,
    /// Timestamp of the measurement
    pub timestamp: String,
}

/// Telemetry monitor state
pub struct TelemetryMonitor {
    system: Mutex<System>,
}

impl TelemetryMonitor {
    /// Create a new telemetry monitor
    pub fn new() -> Self {
        Self {
            system: Mutex::new(System::new_all()),
        }
    }

    /// Collect current telemetry data
    #[instrument(skip(self))]
    pub async fn collect(&self) -> TelemetryData {
        let mut sys = self.system.lock().await;

        // Refresh CPU and memory info
        sys.refresh_cpu_usage();
        sys.refresh_memory();

        // Calculate CPU usage (average across all cores)
        let cpu_usage = sys.cpus().iter().map(|cpu| cpu.cpu_usage()).sum::<f32>()
            / sys.cpus().len() as f32;

        let memory_used = sys.used_memory();
        let memory_total = sys.total_memory();
        let memory_percent = if memory_total > 0 {
            (memory_used as f64 / memory_total as f64 * 100.0) as f32
        } else {
            0.0
        };

        let timestamp = chrono::Local::now().format("%H:%M:%S").to_string();

        let data = TelemetryData {
            cpu_usage,
            memory_used,
            memory_total,
            memory_percent,
            timestamp,
        };

        debug!(
            cpu = %data.cpu_usage,
            memory_percent = %data.memory_percent,
            "Telemetry collected"
        );

        data
    }
}

/// Start the background telemetry task
/// Emits "telemetry-update" events every 10 seconds
#[instrument(skip(app_handle, monitor))]
pub async fn start_telemetry_task(app_handle: AppHandle, monitor: Arc<TelemetryMonitor>) {
    info!("Starting telemetry background task (10s interval)");

    let mut ticker = interval(Duration::from_secs(10));

    // Initial delay to let the app start
    tokio::time::sleep(Duration::from_secs(1)).await;

    loop {
        ticker.tick().await;

        let data = monitor.collect().await;

        // Emit to all windows
        if let Err(e) = app_handle.emit("telemetry-update", &data) {
            tracing::error!(error = %e, "Failed to emit telemetry event");
        } else {
            info!(
                cpu = format!("{:.1}%", data.cpu_usage),
                memory = format!("{:.1}%", data.memory_percent),
                "Telemetry event emitted"
            );
        }
    }
}

/// Tauri command to get current telemetry (on-demand)
#[tauri::command]
#[instrument(skip(state))]
pub async fn get_telemetry(
    state: tauri::State<'_, Arc<TelemetryMonitor>>,
) -> Result<TelemetryData, String> {
    info!("Manual telemetry request");
    Ok(state.collect().await)
}
