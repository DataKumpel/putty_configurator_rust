# Quick Start Guide

## Run the Application

```bash
cargo run
```

The GUI will open with an empty connection list.

## Add Your First Connection

1. Click **"+ Add Connection"** button
2. Fill in the form:
   - **Name**: Give your connection a friendly name (e.g., "My Server")
   - **Type**: Select SSH, Telnet, or Serial
   - **Host**: Enter hostname or IP address
   - **Port**: Enter the port number (default: 22 for SSH)
   - **Username**: (Optional) Your username
   - **Password**: (Optional) Your password
   - **Description**: (Optional) Notes about this connection
   - **Timeout**: Connection timeout in seconds (default: 30)

3. Click **"Save"** to add the connection

## View Connection Details

1. Click on a connection in the left panel
2. The right panel shows all connection details
3. Click **"Connect"** to initiate a connection (feature in development)

## Manage Connections

- **Delete**: Select a connection and click the **"Delete"** button
- **View**: Click any connection to see its complete details
- **Auto-Save**: All connections are automatically saved to:
  - Linux: `~/.config/PuttyConfigurator/connections.json`
  - macOS: `~/Library/Application Support/PuttyConfigurator/connections.json`
  - Windows: `%APPDATA%/PuttyConfigurator/connections.json`

## Build for Release

```bash
cargo build --release
```

The compiled executable will be in `target/release/putty_configurator`

## Development Tasks

Use VS Code's Task Runner (Ctrl+Shift+B):

- **cargo build** - Compile the project
- **cargo run** - Run the application
- **cargo build --release** - Optimized build

Or run in terminal:

```bash
cargo check      # Check for errors without building
cargo fmt        # Format code
cargo clippy     # Lint code for issues
```

---

**Note**: Connection handlers (SSH, Telnet, Serial) are currently not connected. The next phase will implement actual remote connection functionality.
