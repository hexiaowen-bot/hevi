# hevi - Environment Guide

**User-editable**. Claude reads this file before managing services. Update when ports change or new services are added.

---

## Services

| Service Name | Port | Start Command | Stop Command | Verify URL |
|--------------|------|---------------|--------------|------------|
| hevi-server | 8080 | `./target/release/hevi server` | `kill <PID>` | `http://localhost:8080/health` |

---

## Start All Services

### Unix/macOS

```bash
# Build release binary first
cargo build --release

# Start server
./target/release/hevi server --config hevi.toml > /tmp/hevi-server.log 2>&1 &
SERVER_PID=$!
echo "Server started with PID: $SERVER_PID"

# Wait for startup
sleep 3

# Check startup logs
head -30 /tmp/hevi-server.log

# Record PID in task-progress.md
echo "hevi-server PID: $SERVER_PID" >> task-progress.md
```

### Windows

```powershell
# Build release binary first
cargo build --release

# Start server
$env:HEVI_PID = (Start-Process -FilePath ".\target\release\hevi.exe" -ArgumentList "server", "--config", "hevi.toml" -RedirectStandardOutput "$env:TEMP\hevi-server.log" -RedirectStandardError "$env:TEMP\hevi-server.err" -PassThru).Id

# Wait for startup
Start-Sleep -Seconds 3

# Check startup logs
Get-Content "$env:TEMP\hevi-server.log" -TotalCount 30

# Record PID
echo "hevi-server PID: $env:HEVI_PID" | Out-File -Append task-progress.md
```

---

## Verify Services Running

```bash
# Check health endpoint
curl -f http://localhost:8080/health

# Expected response: {"status":"healthy"}

# Alternative: check port
lsof -i :8080  # Unix/macOS
netstat -ano | findstr :8080  # Windows
```

---

## Stop All Services

### By PID (Preferred)

```bash
# Unix/macOS
kill <PID>

# Windows
taskkill /F /PID <PID>
```

### By Port (Fallback)

```bash
# Unix/macOS
lsof -ti :8080 | xargs kill -9

# Windows
for /f "tokens=5" %a in ('netstat -ano ^| findstr :8080') do taskkill /F /PID %a
```

---

## Verify Services Stopped

```bash
# Unix/macOS - expect no output
lsof -i :8080

# Windows - expect no output
netstat -ano | findstr :8080
```

---

## Restart Protocol (4 Steps)

### 1. Kill
```bash
# Use PID from task-progress.md, or fallback to port
kill <PID>
```

### 2. Verify Dead
```bash
# Poll port max 5 seconds
for i in {1..5}; do
  if ! lsof -i :8080 > /dev/null 2>&1; then
    echo "Server stopped"
    break
  fi
  sleep 1
done
```

### 3. Start
```bash
# Start with output capture
./target/release/hevi server --config hevi.toml > /tmp/hevi-server.log 2>&1 &
NEW_PID=$!
echo "New server PID: $NEW_PID"

# Extract and record new PID
sleep 3
head -30 /tmp/hevi-server.log
```

### 4. Verify Alive
```bash
# Poll health endpoint max 10 seconds
for i in {1..10}; do
  if curl -f http://localhost:8080/health > /dev/null 2>&1; then
    echo "Server is healthy"
    break
  fi
  sleep 1
done
```

---

## Environment Activation

**Rust does not require virtual environment activation.**

Just ensure Rust is installed:
```bash
rustc --version  # Should show >= 1.75
cargo --version
```

If using rustup:
```bash
# Ensure correct toolchain
rustup default stable
rustup update
```

---

## Configuration

### Config File (`hevi.toml`)

```toml
[server]
bind = "0.0.0.0:8080"
workers = 4

[storage]
database_url = "sqlite://data/hevi.db"
max_connections = 10

[cluster]
enabled = false
node_id = "node1"
heartbeat_interval = 100

[logging]
level = "info"
format = "json"
```

### Environment Variables

```bash
# Override config file values
export HEVI_SERVER_BIND="0.0.0.0:8080"
export HEVI_STORAGE_DATABASE_URL="sqlite://data/hevi.db"
export HEVI_LOG_LEVEL="debug"
```

---

## Development Mode

For development with auto-reload:

```bash
# Install cargo-watch
cargo install cargo-watch

# Watch and restart on changes
cargo watch -x 'run -- server --config hevi.toml'
```

---

**Last Updated**: 2025-03-16
