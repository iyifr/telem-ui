//! Message Transport Module
//!
//! Lightweight local message transport layer using Tauri's event system.
//! Messages are stored in memory and broadcast to all connected windows.

use std::sync::Arc;

use chrono::Local;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex;
use tracing::{info, instrument};

/// A chat message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    /// Unique message ID
    pub id: u64,
    /// Message sender name
    pub sender: String,
    /// Message content
    pub content: String,
    /// Timestamp when the message was sent
    pub timestamp: String,
    /// Message type for UI styling
    pub message_type: MessageType,
}

/// Type of message for different styling
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum MessageType {
    /// Regular user message
    User,
    /// System notification
    System,
    /// Telemetry info message
    Telemetry,
}

/// Message store state
pub struct MessageStore {
    messages: Mutex<Vec<Message>>,
    next_id: Mutex<u64>,
    app_handle: Mutex<Option<AppHandle>>,
}

impl MessageStore {
    /// Create a new message store
    pub fn new() -> Self {
        Self {
            messages: Mutex::new(Vec::new()),
            next_id: Mutex::new(1),
            app_handle: Mutex::new(None),
        }
    }

    /// Set the app handle for emitting events
    pub async fn set_app_handle(&self, handle: AppHandle) {
        *self.app_handle.lock().await = Some(handle);
    }

    /// Add a new message and broadcast to listeners
    #[instrument(skip(self))]
    pub async fn add_message(
        &self,
        sender: String,
        content: String,
        message_type: MessageType,
    ) -> Message {
        let mut next_id = self.next_id.lock().await;
        let id = *next_id;
        *next_id += 1;

        let timestamp = Local::now().format("%H:%M:%S").to_string();

        let message = Message {
            id,
            sender: sender.clone(),
            content: content.clone(),
            timestamp,
            message_type: message_type.clone(),
        };

        // Store the message
        self.messages.lock().await.push(message.clone());

        // Emit event to frontend
        if let Some(ref handle) = *self.app_handle.lock().await {
            if let Err(e) = handle.emit("new-message", &message) {
                tracing::error!(error = %e, "Failed to emit message event");
            }
        }

        info!(
            id = id,
            sender = %sender,
            message_type = ?message_type,
            "Message added"
        );

        message
    }

    /// Get all messages
    pub async fn get_messages(&self) -> Vec<Message> {
        self.messages.lock().await.clone()
    }

    /// Clear all messages
    #[instrument(skip(self))]
    pub async fn clear_messages(&self) {
        self.messages.lock().await.clear();
        info!("Messages cleared");

        // Emit clear event
        if let Some(ref handle) = *self.app_handle.lock().await {
            let _ = handle.emit("messages-cleared", ());
        }
    }
}

/// Send a message from the user
#[tauri::command]
#[instrument(skip(state))]
pub async fn send_message(
    content: String,
    sender: String,
    state: tauri::State<'_, Arc<MessageStore>>,
) -> Result<Message, String> {
    if content.trim().is_empty() {
        return Err("Message cannot be empty".to_string());
    }

    info!(sender = %sender, "User sending message");

    let message = state
        .add_message(sender, content, MessageType::User)
        .await;

    Ok(message)
}

/// Get all messages
#[tauri::command]
#[instrument(skip(state))]
pub async fn get_messages(
    state: tauri::State<'_, Arc<MessageStore>>,
) -> Result<Vec<Message>, String> {
    info!("Fetching all messages");
    Ok(state.get_messages().await)
}

/// Clear all messages
#[tauri::command]
#[instrument(skip(state))]
pub async fn clear_messages(state: tauri::State<'_, Arc<MessageStore>>) -> Result<(), String> {
    info!("Clearing all messages");
    state.clear_messages().await;
    Ok(())
}

/// Send a system message (internal use)
pub async fn send_system_message(store: &MessageStore, content: String) {
    store
        .add_message("System".to_string(), content, MessageType::System)
        .await;
}
