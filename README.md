# vibeproxy

`vibeproxy` is a desktop-oriented VLESS client manager designed around **XRay-core**. It consists of a high-performance **Rust + Axum** backend process that manages XRay cores and persists configurations in SQLite, and a beautiful, glassmorphic **React + TypeScript + MobX** Single Page Application served directly by the backend to your browser.

---

## Key Features

- **Subscription Parsing**: Import VLESS configuration endpoints directly from subscription links.
- **Outbound Chaining (Cascades)**: Select multiple VLESS configurations to automatically establish multi-hop chain pathways (e.g., routing `SOCKS -> VLESS 1 -> VLESS 2 -> Destination`).
- **Flexible Inbounds**: Spin up SOCKS5 and HTTP local proxy listening ports bound to different profiles/sessions.
- **Config Templates**: Customize and edit Handlebars-based JSON template files to compile your target XRay configuration.
- **HWID & Client Identification**: Native compatibility with subscription endpoints that enforce device access limits (Remnawave/Throne header specifications). It auto-detects HWID, OS, version, and hardware model on start and supports custom overrides.
- **Terminal Log Streaming**: Live, real-time log viewers capturing subprocess output (`stdout` and `stderr` streams separately).

---

## System Architecture

```
┌───────────────────────────────────────────────────────────────┐
│ User Browser (opens http://localhost:7878)                     │
│ React + TypeScript + MobX Single Page App                      │
└──────────────────────────────┬────────────────────────────────┘
                               │ HTTP REST & WebSockets
┌──────────────────────────────▼────────────────────────────────┐
│ Rust Backend (vibeproxy.exe)                                  │
│ - REST API (Axum Router)                                      │
│ - SQLite database (SQLx persistence)                          │
│ - Session manager (spawn / kill child xray processes)         │
│ - WebSocket broker (real-time stdout/stderr streams)          │
└──────────────────────────────┬────────────────────────────────┘
                               │ stdin/stdout pipes
┌──────────────────────────────▼────────────────────────────────┐
│ XRay Subprocess (xray.exe)                                    │
│ Configured by compiled Handlebars templates                   │
└───────────────────────────────────────────────────────────────┘
```

---

## Getting Started

### Prerequisites

1. **XRay-core**: Download and place the [xray-core](https://github.com/XTLS/Xray-core) binary somewhere on your system. You will specify this path in the settings.
2. **Rust**: Installed via [rustup](https://rustup.rs/) (to build the backend).
3. **Bun** or **Node.js**: Installed (to build the frontend).

### 1. Build the Frontend

Compile the React SPA:

```bash
cd frontend
bun install
bun run build
```

This compiles and bundles the assets into `frontend/dist/`.

### 2. Run the Backend

Navigate back to the project root and run:

```bash
cargo run
```

On first startup:
- The server creates `vibeproxy.db` SQLite database.
- It executes database migration scripts.
- It automatically seeds built-in templates (Single VLESS TCP, Single WS+TLS, and Chain VLESS Warp).
- It auto-detects hardware properties (generates a unique HWID, detects OS, OS version, and motherboard model) to configure Remnawave/Throne headers.
- It boots an HTTP web server on **`http://localhost:7878`**.

---

## Configuration & Usage

1. Open **`http://localhost:7878`** in your browser.
2. Go to **Settings** and set your absolute path to the **XRay Binary Path** (e.g., `C:\tools\xray.exe`). Save settings.
3. Define one or more local proxy listening ports in the **Inbound Ports** tab (e.g., SOCKS5 on `1080`).
4. Add your subscription link in the **Subscriptions** tab and click **Refresh** to import available proxy nodes.
5. In **Tunnels (Sessions)**, click **Start New Session** to open the wizard:
   - Select one or more VLESS profiles to act as your outbound chain.
   - Choose which local inbounds will route through it.
   - Choose a configuration template (e.g., Single VLESS / TCP).
   - Click **Compile & Run Tunnel** to spawn XRay.
6. Check **Logs** to view stdout and stderr output in real time.
