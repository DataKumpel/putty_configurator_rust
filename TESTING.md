# Testing Connection Options

This document outlines various ways to test the PuTTY Configurator's remote connection functionality.

## Option 1: Localhost SSH Server

**Difficulty**: Easy (if SSH is already running)

Test by connecting to your local SSH server if one is running.

**Configuration**:
- **Host**: `localhost`
- **Port**: `22`
- **Username**: your local username
- **Password**: your password
- **Type**: SSH

**Check if SSH is available**:
```bash
ssh localhost "echo OK"
```

**Pros**:
- No setup required if SSH is running
- Tests real SSH functionality
- Tests actual authentication

**Cons**:
- May not have SSH server running
- Requires actual system credentials

---

## Option 2: Simple Python Echo Server

**Difficulty**: Easy (no dependencies)

Create a quick echo server for testing without needing a real SSH/Telnet server.

**Setup**:
Open terminal and run:
```bash
python3 << 'EOF'
import socket
import threading

def handle_client(conn, addr):
    print(f"Connection from {addr}")
    conn.send(b"Welcome to Test Server\n> ")
    while True:
        data = conn.recv(1024)
        if not data:
            break
        print(f"Received: {data.decode()}")
        conn.send(f"Echo: {data.decode()}\n> ".encode())
    conn.close()

server = socket.socket()
server.bind(('localhost', 9999))
server.listen(5)
print("Test server listening on localhost:9999")
while True:
    conn, addr = server.accept()
    threading.Thread(target=handle_client, args=(conn, addr)).start()
EOF
```

**App Configuration**:
- **Host**: `localhost`
- **Port**: `9999`
- **Username**: (any)
- **Password**: (any)
- **Type**: Telnet

**Pros**:
- Quick to set up
- Full control over server
- Can modify behavior easily
- Tests TCP connection and data exchange

**Cons**:
- Not a real protocol (SSH/Telnet)
- Server blocks terminal (keep it running separately)

---

## Option 3: Docker SSH Server

**Difficulty**: Medium (requires Docker)

Run a real SSH server in Docker for more realistic testing.

**Setup**:
```bash
docker run -d --name test-ssh -p 2222:22 \
  -e PUID=1000 -e PGID=1000 \
  linuxserver/openssh-server
```

**App Configuration**:
- **Host**: `localhost`
- **Port**: `2222`
- **Username**: `linuxserver`
- **Password**: `linuxserver`
- **Type**: SSH

**Check if it's running**:
```bash
ssh -p 2222 linuxserver@localhost
# password: linuxserver
```

**Stop the server**:
```bash
docker stop test-ssh && docker rm test-ssh
```

**Pros**:
- Real SSH server
- Easy to start/stop
- Clean isolation
- Can test real SSH protocol

**Cons**:
- Requires Docker installed
- Takes slightly longer to set up

---

## Option 4: Public Telnet Test Server

**Difficulty**: Easy (public internet)

Test with a public server for fun and to verify Telnet connectivity.

**App Configuration**:
- **Host**: `telnet.towel.blinkenlights.nl`
- **Port**: `23`
- **Username**: (any)
- **Password**: (any)
- **Type**: Telnet

**What to expect**: Star Wars ASCII art animation starts!

**Pros**:
- Zero setup
- Proves Telnet works
- Fun to demo
- Tests external network connectivity

**Cons**:
- Internet dependent
- Public server (may be slow)
- Limited interaction capability

---

## Testing Sequence

**Recommended order** (from simplest to most complex):

1. **Python Echo Server** - Fastest, full control
2. **Public Telnet** - Proves concept works, fun
3. **Docker SSH** - Real SSH protocol
4. **Localhost SSH** - If available

---

## What to Test in Each Connection

Once connected, try these actions:

1. **Type a message**: 
   - Type something and click "Send"
   - Verify output appears in terminal

2. **Multiple messages**:
   - Send several messages
   - Check they all appear

3. **Disconnect**:
   - Click "Disconnect" button
   - Verify connection closes gracefully

4. **Connection list**:
   - Go back to connection list
   - Verify terminal view closes
   - Select another connection

5. **Error handling**:
   - Try connecting to wrong host/port
   - Verify error message displays

---

## Debugging Tips

If a connection fails:

1. **Check the app message**:
   - Error message should appear at top

2. **Verify server is running**:
   - Test with `telnet` or `ssh` command directly

3. **Check network connectivity**:
   - Ping the host: `ping localhost`

4. **Check port availability**:
   - For Python server: `lsof -i :9999`

5. **Review logs**:
   - Check terminal where server is running
   - Should show connection attempts
