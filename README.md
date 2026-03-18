# Jedis

A lightweight, persistent key-value store for the command line, inspired by Redis. Jedis runs a local TCP server to manage your data and persists it to disk automatically.

## Installation

```bash
git clone https://github.com/your-username/jedis
cd jedis
cargo install --path .
```

## Quick Start

Start the server, then use any command:

```bash
jedis start
jedis set name "John Doe"
jedis get name
# John Doe
```

## Commands

### Server

| Command | Description |
|---|---|
| `jedis start` | Start the Jedis server in the background |
| `jedis stop` | Stop the running server |
| `jedis status` | Check whether the server is running |

### Data

| Command | Description |
|---|---|
| `jedis set <key> <value>` | Store or update a value |
| `jedis get <key>` | Retrieve a value by key |
| `jedis delete <key>` | Delete a key-value pair |
| `jedis list` | List all stored key-value pairs |

## Usage Examples

```bash
# Start the server
jedis start
# Jedis server started

# Store values
jedis set username alice
# Inserted: New value inserted

jedis set username bob
# Updated: replace old value alice with value bob

# Retrieve a value
jedis get username
# bob

# List everything in the store
jedis list
# username -> bob

# Delete a key
jedis delete username
# Key: username with value: bob deleted successfully

# Check server health
jedis status
# Server is running

# Shut down the server
jedis stop
```

## How It Works

Jedis uses a client-server architecture over a local TCP connection (`127.0.0.1:1134`).

- **Server**: runs as a background process, owns the data, and handles persistence
- **CLI**: each command connects to the server, performs the operation in memory, and sends the updated store back to be written to disk
- **Persistence**: data is saved as JSON at `~/.local/share/jedis/store.json` and reloaded automatically when the server starts

## Notes

- The server must be running before using `get`, `set`, `delete`, or `list`
- Data is persisted after every write operation (`set`, `delete`)
- All values are stored as strings
