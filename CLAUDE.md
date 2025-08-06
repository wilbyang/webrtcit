# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a Rust-based WebRTC implementation that creates a peer connection server. The application establishes WebRTC connections, handles data channels, and provides signaling through an HTTP server.

## Core Architecture

### Application Structure
- **main.rs**: Primary WebRTC peer connection logic, handles offers/answers, data channels, and connection lifecycle
- **signal.rs**: HTTP signaling server and base64 encoding/decoding utilities for SDP exchange
- **Cargo.toml**: Rust 2024 edition with WebRTC, HTTP, and async dependencies

### Key Components
- **WebRTC Peer Connection**: Uses `webrtc` crate for full WebRTC implementation with media engine and interceptors
- **HTTP Signaling Server**: Hyper-based server on port 9765 that accepts SDP offers via POST `/sdp`
- **Data Channel Communication**: Bidirectional messaging with automatic random message generation every 5 seconds
- **ICE Configuration**: Uses Google STUN server (`stun:stun.l.google.com:19302`) for NAT traversal

### Data Flow
1. HTTP server starts on port 9765 awaiting SDP offers
2. Incoming offer received via POST `/sdp` and base64 decoded
3. WebRTC peer connection created with media engine and interceptors
4. Answer generated and returned as base64-encoded SDP
5. Data channels established for bidirectional communication
6. Connection maintained until failure or manual termination

## Development Commands

### Build and Run
```bash
cargo build                    # Build the project
cargo run                      # Run the WebRTC server
cargo build --release          # Production build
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