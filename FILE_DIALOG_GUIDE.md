# File Dialog Configuration Management

## Overview

The PuTTY Configurator now features a professional file dialog system for managing multiple connection profiles. Users can now:

✅ **Save Profiles** - Click "💾 Save Config" to open a native save dialog
✅ **Load Profiles** - Click "📂 Load Config" to open a native load dialog
✅ **Multiple Profiles** - Create and manage different connection configuration files
✅ **Native Dialogs** - Uses your operating system's native file browser

## Features

### Save Configuration Dialog

When you click **"💾 Save Config"**:

1. A native file save dialog opens
2. Default filename: `connections.json`
3. File type filter: JSON files only
4. Location: Defaults to the directory of the currently loaded config
5. You can navigate to any location on your computer
6. Choose a new filename and location
7. Click "Save" to persist your connections

**Use Cases:**
- Save different connection profiles for different projects
- Create backups with timestamps (e.g., `connections_2026-01-27.json`)
- Organize profiles by team or environment (e.g., `dev_connections.json`, `prod_connections.json`)

### Load Configuration Dialog

When you click **"📂 Load Config"**:

1. A native file open dialog opens
2. File type filter: JSON files only (.json)
3. Location: Defaults to the directory of the currently loaded config
4. You can navigate to any location on your computer
5. Select a JSON configuration file
6. Click "Open" to load all connections from that file

**Use Cases:**
- Switch between different connection profiles
- Load team-shared connection configurations
- Restore from backup files
- Try different profile layouts

## Workflow Examples

### Example 1: Create Work and Personal Profiles

```
1. Add your work connections (servers A, B, C)
2. Click "💾 Save Config"
3. Navigate to Documents folder
4. Name it: "work_connections.json"
5. Click Save

6. Delete all connections in the app (clear for new profile)
7. Add your personal connections (home server, NAS, etc)
8. Click "💾 Save Config"
9. Name it: "personal_connections.json"
10. Click Save

Now you have two profiles:
  ~/Documents/work_connections.json
  ~/Documents/personal_connections.json

To switch between them:
  - Click "📂 Load Config"
  - Select "work_connections.json" → Click Open
  (All work connections load)
  - Click "📂 Load Config"
  - Select "personal_connections.json" → Click Open
  (All personal connections load)
```

### Example 2: Daily Backups

```
1. Each day, make a backup before making changes:
   - Click "💾 Save Config"
   - Name: "connections_backup_2026-01-27.json"
   - Save to: ~/Backups/

2. If you accidentally delete connections:
   - Click "📂 Load Config"
   - Navigate to ~/Backups/
   - Select the backup file from that day
   - Click Open → All restored!
```

### Example 3: Team Collaboration

```
1. Team lead creates a master connections file with all servers:
   - File: "team_servers_master.json"

2. Share this file with team members via:
   - Email attachment
   - Cloud storage (Google Drive, OneDrive)
   - Git repository
   - Network share

3. Team members load it:
   - Click "📂 Load Config"
   - Select "team_servers_master.json"
   - Click Open
   - All server connections are available!

4. If they add their own connections:
   - Click "💾 Save Config"
   - Name: "team_servers_with_my_additions.json"
   - Save to personal folder
   - Now they have both original + their additions
```

### Example 4: Environment-Specific Profiles

```
Files organized by environment:
  development_connections.json    (DEV servers)
  staging_connections.json        (STAGING servers)
  production_connections.json     (PROD servers)

Quick switching:
  1. "📂 Load Config" → select "development_connections.json"
  2. Work with DEV connections
  3. "📂 Load Config" → select "staging_connections.json"
  4. Work with STAGING connections
  5. "📂 Load Config" → select "production_connections.json"
  6. Work with PROD connections (be careful!)
```

## File Dialog Behavior

### Save Dialog

**Features:**
- Filters to show only `.json` files
- Shows folders and JSON files
- Auto-appends `.json` extension if not provided
- Shows full file path after save
- Success message: "✅ Saved: filename.json"

**Default Behavior:**
- Opens in the parent directory of currently loaded config
- Suggests filename: "connections.json"
- Creates new files or overwrites existing ones (with confirmation)

### Load Dialog

**Features:**
- Filters to show only `.json` files
- Shows folders and JSON files
- Can navigate your entire file system
- Shows file path in status bar after load
- Success message: "✅ Loaded: filename.json"

**Default Behavior:**
- Opens in the parent directory of currently loaded config
- Shows JSON files for selection
- Can only select one file at a time

## Status Bar Information

The status bar (bottom of window) now shows:

```
Config: connections.json | Connections: 5
```

- **Config:** The filename of the currently loaded profile
- **Connections:** Total number of connections in the current profile

This helps you know which profile you're working with.

## Technical Details

### File Dialog Implementation

- **Library:** `rfd` (Rust File Dialog)
- **Type:** Native, cross-platform file dialogs
- **Platforms:**
  - **Windows:** Windows native dialog (Windows API)
  - **macOS:** macOS native dialog (Cocoa)
  - **Linux:** GTK file chooser (if available) or fallback

### Message Flow

```
User clicks button
    ↓
Dialog opens (native OS dialog)
    ↓
User selects file/location
    ↓
Path sent back to application
    ↓
File loaded/saved
    ↓
Status message shown
```

## Tips & Best Practices

### ✅ Do:
- Use descriptive filenames (e.g., `aws_prod.json`, `lab_servers.json`)
- Organize profiles by team, environment, or project
- Create regular backups of important profiles
- Keep JSON files in a backup location
- Share profiles with your team for consistency

### ❌ Don't:
- Edit file names while the app is running (rename on disk before opening)
- Store passwords in plaintext (this is a known limitation)
- Mix connection types in confusing ways
- Keep production credentials in easily accessible files

## Troubleshooting

### Dialog doesn't open
- Check if file manager process is running
- Try restarting the application
- On Linux, ensure GTK is installed: `sudo apt-get install libgtk-3-0`

### File not found after saving
- Check the correct location in your file system
- On macOS: Finder → Cmd+Shift+G → Paste path
- On Windows: Use File Explorer to navigate
- On Linux: Use File Manager or `ls` command

### Can't load recently saved file
- Ensure JSON syntax is valid
- Try opening file in text editor to verify format
- Check file permissions (needs read access)

### Wrong profile loaded
- Check the filename in the status bar
- Use "📂 Load Config" to select the correct file
- Save each profile with a unique, descriptive name

## See Also

- [JSON_PERSISTENCE.md](JSON_PERSISTENCE.md) - Manual JSON editing guide
- [example_connections.json](example_connections.json) - Example file format
- [QUICKSTART.md](QUICKSTART.md) - Getting started guide
