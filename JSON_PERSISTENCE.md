# JSON Persistence Guide

## Overview

PuTTY Configurator stores all your connections in a human-readable JSON file. This means you can:

✅ **Edit connections by hand** - No need to use the UI every time
✅ **Version control** - Commit connections.json to git
✅ **Share configurations** - Send the JSON file to colleagues
✅ **Bulk import/export** - Work with connections programmatically
✅ **Backup easily** - Simple copy-paste of one file

## File Format

```json
{
  "connections": [
    {
      "id": "unique-id-here",
      "name": "My Production Server",
      "description": "Main database server",
      "connection_type": "SSH",
      "host": "db.example.com",
      "port": 2222,
      "username": "admin",
      "password": "my_password",
      "timeout": 30
    },
    {
      "id": "another-id",
      "name": "Serial Arduino",
      "description": null,
      "connection_type": "Serial",
      "host": "/dev/ttyUSB0",
      "port": 9600,
      "username": null,
      "password": null,
      "timeout": 10
    }
  ]
}
```

## Field Reference

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `id` | String | Yes | Unique identifier (auto-generated UUID if using UI) |
| `name` | String | Yes | Connection display name |
| `description` | String/null | No | Optional notes about the connection |
| `connection_type` | String | Yes | `SSH`, `Telnet`, or `Serial` |
| `host` | String | Yes | Hostname, IP, or serial port path |
| `port` | Number | Yes | Port number (or baud rate for serial) |
| `username` | String/null | No | Login username (optional) |
| `password` | String/null | No | Login password (optional) |
| `timeout` | Number | Yes | Timeout in seconds (default 30) |

## Usage Workflows

### Workflow 1: Manual JSON Editing

1. Open your connections file in any text editor:
   ```bash
   # Linux
   nano ~/.config/PuttyConfigurator/connections.json
   
   # macOS
   nano ~/Library/Application\ Support/PuttyConfigurator/connections.json
   ```

2. Edit or add connections directly

3. Save the file

4. In the app, click **📂 Load Config** to refresh

### Workflow 2: Backup and Restore

```bash
# Backup
cp ~/.config/PuttyConfigurator/connections.json backup_connections.json

# Restore
cp backup_connections.json ~/.config/PuttyConfigurator/connections.json
```

### Workflow 3: Version Control

```bash
# Add to git (in your project)
git add connections.json
git commit -m "Add database connection configs"
git push
```

### Workflow 4: Share Connections

1. Export:
   ```bash
   cp ~/.config/PuttyConfigurator/connections.json team_connections.json
   ```

2. Send `team_connections.json` to teammates

3. They can copy it to their config directory:
   ```bash
   cp team_connections.json ~/.config/PuttyConfigurator/connections.json
   ```

## Auto-Save vs Manual Save

| Action | Auto-Saved? | Manual Save? |
|--------|-----------|--------------|
| Add connection via UI | ✅ Yes | - |
| Delete connection | ✅ Yes | - |
| Edit in JSON file | ❌ No | ✅ Click "📂 Load Config" |
| Force save | - | ✅ Click "💾 Save Config" |

## Tips & Best Practices

### ✅ Do:
- Keep JSON format valid (use validator if unsure)
- Use meaningful connection names
- Add descriptions for shared configs
- Backup your connections.json regularly
- Use unique IDs for each connection

### ❌ Don't:
- Break the JSON structure (mismatched braces)
- Remove the `"connections"` array wrapper
- Use duplicate IDs
- Edit the file while the app is running (race condition)

## JSON Validation

Before loading an edited file, you can validate it online:
- [jsonlint.com](https://www.jsonlint.com)
- Or in your editor with JSON plugins

## Troubleshooting

### File not loading
- Check JSON syntax is valid
- Ensure file path is correct
- Look for error message in the UI

### Connections disappeared
- Check if file was accidentally deleted
- Restore from backup
- Check permissions on the config directory

### Can't edit file
- Make sure you have write permissions
- Close the app before editing (optional but safer)
- Use a text editor, not binary editors

## Examples

See [example_connections.json](../example_connections.json) in the project for complete examples.
