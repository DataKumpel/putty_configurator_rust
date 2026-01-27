# PuTTY Configurator

A Rust application for managing remote connections (SSH, Telnet, Serial) with an intuitive GUI interface.

## Features

- **Multi-Protocol Support**: SSH, Telnet, and Serial connections
- **Connection Management**: Easy addition and organization of saved connections
- **Intuitive UI**: Simple panel-based interface for managing and launching connections
- **Configuration Persistence**: Save and restore connection settings
- **Connection History**: Track recently used connections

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
