# PuTTY Configurator - Development Guide

## Project Setup Complete ✅

Your remote connection manager application has been successfully scaffolded and compiled!

## Quick Start

### Building the Project

```bash
cargo build          # Debug build
cargo build --release  # Release build
```

### Running the Application

```bash
cargo run
```

Or use the VS Code task:
- Press `Ctrl+Shift+B` (or `Cmd+Shift+B` on Mac) to run the default build task
- Use `Terminal` → `Run Task` → `cargo run` to execute the application

## Project Structure

```
putty_configurator_rust/
├── src/
│   ├── main.rs                 # Application entry point
│   ├── connections/mod.rs      # Connection model and traits
│   ├── config/mod.rs           # Configuration persistence
│   ├── manager/mod.rs          # Connection management logic
│   ├── ui/
│   │   ├── mod.rs              # UI module exports
│   │   ├── app.rs              # Main application logic (iced)
│   │   └── widgets.rs          # Reusable UI components
│   └── lib.rs (optional)       # Library exports
├── Cargo.toml                  # Project dependencies
├── README.md                   # Project documentation
└── .vscode/tasks.json          # Build and run tasks
```

## Current Features

✅ **Connection Management**
- Add new connections with intuitive form
- List all saved connections
- Select connection to view details
- Delete connections
- Configuration auto-save/load to JSON

✅ **Multi-Protocol Support**
- SSH protocol
- Telnet protocol
- Serial connections
- Easy to extend for more protocols

✅ **UI Interface**
- Connection panel on the left (list)
- Details view on the right
- Action buttons (Add, Connect, Delete)
- Form-based connection creation
- Status messages for user feedback

## Next Steps for Development

### 1. Implement Actual Connection Handlers

Currently, the `ConnectPressed` message shows a placeholder. Implement these:

- **SSH Handler** - Use `russh` crate for SSH connections
- **Telnet Handler** - Use `telnet` crate for Telnet connections
- **Serial Handler** - Use `serialport` crate for serial ports

Example handler structure in `src/connections/handlers/`:
```rust
// ssh_handler.rs
pub struct SSHHandler { ... }

#[async_trait]
impl ConnectionHandler for SSHHandler {
    async fn connect(&self, connection: &Connection) -> Result<(), String> { ... }
    async fn send(&self, data: &str) -> Result<(), String> { ... }
    async fn receive(&self) -> Result<String, String> { ... }
}
```

### 2. Implement Terminal Integration

Add a terminal emulator widget to display actual terminal output:
- Integrate with `vte` or `x11-clipboard` for terminal rendering
- Display connection output in the UI
- Handle user input and send to remote

### 3. Enhanced Connection Settings

Add more connection options:
- SSH key authentication
- Connection timeouts and retries
- Terminal emulation type selection
- Port forwarding configuration
- Proxy settings

### 4. Connection History & Recent Connections

- Track recently used connections
- Quick access section in UI
- Connection usage statistics

### 5. UI Improvements

- Connection group/categories
- Search/filter connections
- Edit existing connections
- Connection duplication
- Import/Export configurations
- Dark/Light theme toggle
- Custom styling

### 6. Advanced Features

- Session management (multiple connections open)
- Macro/Script support
- Command automation
- Connection logging
- Security: Password encryption in config
- Connection status indicators
- Reconnect on disconnect

## Dependencies

Current Cargo.toml includes:

```toml
iced = "0.12"          # GUI Framework
tokio = "1"            # Async runtime
serde = "1.0"          # Serialization
serde_json = "1.0"     # JSON handling
directories = "5.0"    # Cross-platform config dirs
russh = "0.37"         # SSH support
telnet = "0.2"         # Telnet support
serialport = "4.3"     # Serial port support
```

## Configuration File Location

Connections are saved to:
- **Linux**: `~/.config/PuttyConfigurator/connections.json`
- **macOS**: `~/Library/Application Support/PuttyConfigurator/connections.json`
- **Windows**: `%APPDATA%/PuttyConfigurator/connections.json`

## Available Commands

```bash
# Build
cargo build
cargo build --release

# Run
cargo run
cargo run --release

# Check for errors
cargo check

# Format code
cargo fmt

# Lint code
cargo clippy

# Run tests (when added)
cargo test

# Clean build artifacts
cargo clean
```

## VS Code Tasks

Three tasks are configured:

1. **cargo build** - Debug build (Ctrl+Shift+B)
2. **cargo run** - Run the application
3. **cargo build --release** - Optimized release build

Access via: `Terminal` → `Run Task` → Select task name

## Troubleshooting

### Build Fails
- Run `cargo clean` to remove stale artifacts
- Ensure Rust is up to date: `rustup update`

### GUI doesn't appear
- Check that your system has X11 or Wayland running (Linux)
- Ensure graphics drivers are installed

### Connection string errors
- Verify host/port format in connection form
- Check timeout value is a valid number

## Code Style

The project follows Rust conventions:
- Run `cargo fmt` before committing
- Run `cargo clippy` to catch potential issues
- Keep functions focused and small
- Use descriptive variable names

## Testing

When ready to add tests:

```bash
# Add tests to src files with #[cfg(test)] modules
# Then run:
cargo test
```

## License

MIT License - See LICENSE file for details

---

**Happy coding!** 🚀 The foundation is ready. Start implementing the connection handlers next!
