# Telem UI - Desktop Chat Client with System Telemetry

A Tauri-based desktop application featuring a two-pane chat interface with real-time system telemetry monitoring.

## Features

- **Two-Pane Interface**: Left pane displays chat messages, right pane shows live system telemetry
- **Real-time Telemetry**: CPU and memory usage updated every 10 seconds via background async task
- **Non-blocking UI**: Telemetry monitoring runs independently without blocking user input
- **Message Transport**: Lightweight local message system using Tauri's event-based IPC
- **Structured Logging**: All UI actions, messages, and telemetry events are logged with `tracing`

## Operating System

Developed and tested on **macOS (Darwin 23.6.0)**

## Prerequisites

- [Rust](https://rustup.rs/) (latest stable)
- [Node.js](https://nodejs.org/) (v18+)
- [Tauri CLI](https://tauri.app/) (`cargo install tauri-cli`)

## Build Instructions

### Development Mode

```bash
cd telem-ui
npm install
cargo tauri dev
```

### Production Build

```bash
cd telem-ui
npm install
cargo tauri build
```

The built application will be in `src-tauri/target/release/bundle/`.

## Architecture

```
telem-ui/
├── src/                          # React Frontend
│   ├── main.tsx                  # Frontend entry point
│   ├── App.tsx                   # Main app code
│   ├── types.ts                  # Types
│   ├── styles.css                # Styles
│   └── components/
│
├── src-tauri/                    # Rust Backend
│   ├── src/
│   │   ├── main.rs               # Application entry, Tauri setup, logging init
│   │   ├── telemetry.rs          # CPU/memory monitoring
│   │   └── transport.rs          # Message storage and event emission
│   ├── Cargo.toml                # Rust Deps.
│   └── tauri.conf.json           # Tauri config.
│
├── package.json                  # Node.js dependencies
├── vite.config.ts                # Vite bundler configuration
└── tsconfig.json                 # TypeScript configuration
```

### Module Separation

1. **UI Layer** (`src/components/`): React components handling user interaction
   - Event listeners for Tauri events (`new-message`, `telemetry-update`)
   - Invokes Tauri commands for sending messages and fetching data

2. **Telemetry Module** (`telemetry.rs`):
   - `TelemetryMonitor`: Collects CPU/memory stats using `sysinfo` crate
   - `start_telemetry_task()`: Async background task emitting events every 10s
   - `get_telemetry`: Tauri command for on-demand telemetry requests

3. **Transport Module** (`transport.rs`):
   - `MessageStore`: In-memory message storage with Tokio Mutex
   - `send_message`, `get_messages`, `clear_messages`: Tauri commands
   - Broadcasts new messages via Tauri's event system

4. **Logging** (`main.rs`):
   - Structured logging via `tracing` and `tracing-subscriber`
   - Configurable log levels via `RUST_LOG` environment variable
   - All actions instrumented with `#[instrument]` attribute

## Key Dependencies

### Rust (Backend)
- `tauri` - Desktop app framework
- `tokio` - Async runtime for background tasks
- `sysinfo` - Cross-platform CPU/memory monitoring
- `tracing` / `tracing-subscriber` - Structured logging
- `serde` - Serialization for IPC.

### React (Frontend)
- `react` / `react-dom` - UI framework
- `@tauri-apps/api` - Tauri IPC bindings
- `vite` - Build tool and dev server

## Event Flow

```
┌─────────────────┐     telemetry-update      ┌─────────────────┐
│   Telemetry     │ ────────────────────────► │    React UI     │
│   Background    │                           │  TelemetryPane  │
│     Task        │                           │                 │
└─────────────────┘                           │                 │
                                              │                 │
┌─────────────────┐      new-message          │                 │
│   MessageStore  │ ────────────────────────► │  MessagesPane   │
│                 │                           │                 │
└─────────────────┘                           └─────────────────┘
        ▲                                             │
        │          invoke("send_message")             │
        └─────────────────────────────────────────────┘
```

## Future Improvements

With more time, I'd add persistence—right now everything lives in memory, so messages and telemetry data vanish when you close the app. SQLite would be a natural fit here since Tauri already has good support for it. Being able to look back at CPU/memory trends over hours or days would make the telemetry pane much more useful.

The other thing I'd explore is WebSocket support for the message transport. Currently it's local-only, but having an optional remote backend would enable multi-device sync and open up interesting use cases like monitoring a remote machine's telemetry from your laptop

## License

MIT
