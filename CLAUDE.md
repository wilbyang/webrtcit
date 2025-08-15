# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a Rust-based WebRTC implementation with both server and client components. The server creates peer connections and handles signaling through HTTP, while the client initiates connections and establishes data channels for bidirectional communication.

## Core Architecture

### Application Structure
- **main.rs**: WebRTC server binary that waits for SDP offers and establishes peer connections
- **client.rs**: WebRTC client library that creates offers and connects to the server
- **bin/client.rs**: Standalone client binary for easy execution
- **signal.rs**: HTTP signaling utilities and base64 encoding/decoding for SDP exchange
- **lib.rs**: Library interface exposing client and signal modules
- **Cargo.toml**: Rust 2024 edition with dual binary configuration (server/client)

### Key Components
- **WebRTC Peer Connection**: Uses `webrtc` crate for full WebRTC implementation with media engine and interceptors
- **HTTP Signaling Server**: Hyper-based server on port 9765 that accepts SDP offers via POST `/sdp`
- **Data Channel Communication**: Interactive bidirectional messaging controlled by console input
- **ICE Configuration**: Uses Google STUN server (`stun:stun.l.google.com:19302`) for NAT traversal

### Data Flow
#### Server Side
1. HTTP server starts on port 9765 awaiting SDP offers
2. Incoming offer received via POST `/sdp` and base64 decoded
3. WebRTC peer connection created with media engine and interceptors
4. Answer generated and returned as base64-encoded SDP in HTTP response
5. Data channels accepted and interactive console input enabled for messaging

#### Client Side
1. WebRTC peer connection created with data channel
2. SDP offer generated and sent to server via HTTP POST `/sdp`
3. Client waits for server's base64 answer in HTTP response
4. Connection established automatically and bidirectional messaging begins
5. Interactive console input enabled for sending custom messages

## Development Commands

### Build and Run
```bash
cargo build                    # Build both server and client binaries
cargo run --bin server         # Run the WebRTC server
cargo run --bin client         # Run the WebRTC client (connects to localhost:9765)
cargo run --bin client http://192.168.1.100:9765  # Connect client to specific server
cargo build --release          # Production build for both binaries
```

### Testing Connection
```bash
# Terminal 1: Start the server
cargo run --bin server

# Terminal 2: Start the client (in separate terminal)
cargo run --bin client

# The connection will establish automatically via HTTP signaling
# No manual copy/paste required - the client will receive the answer via HTTP
# Once connected, type messages in either terminal and press Enter to send
```

### Interactive Messaging
```bash
# After connection is established in both terminals:
# 1. Type any message in the server terminal and press Enter
# 2. Type any message in the client terminal and press Enter
# 3. Messages appear in both terminals showing bidirectional communication
# 4. Use Ctrl+C to stop either server or client
```

### Testing and Quality
```bash
cargo test                     # Run tests (if any exist)
cargo clippy                   # Lint checking
cargo fmt                      # Code formatting
cargo check                    # Fast compile check without codegen
```

### Dependencies
```bash
cargo update                   # Update dependencies
cargo tree                     # View dependency tree
cargo audit                    # Security audit (requires cargo-audit)
```

## Technical Implementation Details

### WebRTC Setup Pattern
The application follows a standard WebRTC server pattern:
- MediaEngine with default codecs registration
- InterceptorRegistry for RTP/RTCP pipeline features (NACKs, reports)
- APIBuilder combining media engine and interceptor registry
- RTCConfiguration with ICE servers for connection establishment

### Async Architecture
- Tokio runtime with multi-threaded executor
- Channel-based communication between HTTP server and main application
- Event-driven callbacks for connection state changes and data channel events
- Proper cleanup and graceful shutdown handling

### Signaling Protocol
- HTTP POST endpoint `/sdp` accepts base64-encoded SDP offers
- Automatic base64 encoding/decoding for SDP exchange
- Single signaling exchange (no trickle ICE) - waits for complete ICE gathering
- Global state management using lazy_static for channel communication

## Security Considerations
- Server binds to `0.0.0.0` (all interfaces) - consider localhost for development
- No authentication on signaling endpoint - production deployments should add security
- Uses external STUN server - consider privacy implications for production use