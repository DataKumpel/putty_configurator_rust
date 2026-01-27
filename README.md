# PuTTY Configurator

A Rust application for managing remote connections (SSH, Telnet, Serial) with an intuitive GUI interface.

## Features

- **Multi-Protocol Support**: SSH, Telnet, and Serial connections
- **Connection Management**: Easy addition and organization of saved connections
- **Intuitive UI**: Simple panel-based interface for managing and launching connections
- **Configuration Persistence**: Save and restore connection settings in JSON format
- **File Dialog Support**: Native file dialogs for managing multiple connection profiles
- **Profile Management**: Create, load, and switch between different configuration files
- **Editable Config**: Manually edit connections.json for advanced use cases
- **Connection History**: View and select from saved connections
- **Auto-save**: Changes automatically saved on connection add/delete

## Building

### Prerequisites

- Rust 1.70 or later
- Cargo

### Compile

```bash
cargo build --release
```

### Run

```bash
cargo run
```

## Configuration

### File Management

The application features native file dialogs for professional profile management:

- **💾 Save Config** - Open file save dialog to save current connections to a custom location
- **📂 Load Config** - Open file open dialog to load connections from any file
- Create and manage multiple connection profiles (work, personal, projects, etc.)
- Switch between profiles with native file dialogs
- Organize profiles by team, environment, or purpose

### File Location

Default location for connections (auto-created if using the default):
- **Linux**: `~/.config/PuttyConfigurator/connections.json`
- **macOS**: `~/Library/Application Support/PuttyConfigurator/connections.json`
- **Windows**: `%APPDATA%/PuttyConfigurator/connections.json`

### Manual Editing

You can edit `connections.json` directly in your text editor to:
- Bulk add or modify connections
- Change settings without using the UI
- Import/export configurations

See [example_connections.json](example_connections.json) for the format.

## Project Structure

- `src/main.rs` - Application entry point
- `src/ui/` - UI components and application logic
- `src/connections/` - Connection protocol implementations
- `src/config/` - Configuration and persistence
- `src/manager/` - Connection management logic

## Development

### Running in Debug Mode

```bash
cargo run
```

### Testing

```bash
cargo test
```

## Architecture

The application uses the **iced** GUI framework for cross-platform UI rendering and **tokio** for async connection handling.

### Connection Architecture

Each protocol (SSH, Telnet, Serial) implements a common `Connection` trait allowing unified management and interaction.

## License

MIT
