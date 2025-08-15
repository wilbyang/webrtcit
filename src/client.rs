use std::sync::Arc;
use anyhow::Result;
use tokio::io::AsyncBufReadExt;
use webrtc::api::interceptor_registry::register_default_interceptors;
use webrtc::api::media_engine::MediaEngine;
use webrtc::api::APIBuilder;
use webrtc::data_channel::data_channel_message::DataChannelMessage;
use webrtc::ice_transport::ice_server::RTCIceServer;
use webrtc::interceptor::registry::Registry;
use webrtc::peer_connection::configuration::RTCConfiguration;
use webrtc::peer_connection::peer_connection_state::RTCPeerConnectionState;
use webrtc::peer_connection::sdp::session_description::RTCSessionDescription;

use crate::signal;

pub async fn run_client(server_url: &str) -> Result<()> {
    println!("Starting WebRTC client...");
    
    // Create MediaEngine and register default codecs
    let mut m = MediaEngine::default();
    m.register_default_codecs()?;

    // Create InterceptorRegistry with default interceptors
    let mut registry = Registry::new();
    registry = register_default_interceptors(registry, &mut m)?;

    // Create API with MediaEngine and InterceptorRegistry
    let api = APIBuilder::new()
        .with_media_engine(m)
        .with_interceptor_registry(registry)
        .build();

    // Configure ICE servers
    let config = RTCConfiguration {
        ice_servers: vec![RTCIceServer {
            urls: vec!["stun:stun.l.google.com:19302".to_owned()],
            ..Default::default()
        }],
        ..Default::default()
    };

    // Create peer connection
    let peer_connection = Arc::new(api.new_peer_connection(config).await?);

    let (done_tx, mut done_rx) = tokio::sync::mpsc::channel::<()>(1);

    // Handle connection state changes
    peer_connection.on_peer_connection_state_change(Box::new(move |s: RTCPeerConnectionState| {
        println!("Client: Peer Connection State has changed: {s}");

        if s == RTCPeerConnectionState::Connected {
            println!("Client: Successfully connected to peer!");
        }

        if s == RTCPeerConnectionState::Failed {
            println!("Client: Peer Connection has failed, exiting");
            let _ = done_tx.try_send(());
        }

        Box::pin(async {})
    }));

    // Create a data channel
    let data_channel = peer_connection
        .create_data_channel("data", None)
        .await?;

    let d1 = Arc::clone(&data_channel);
    data_channel.on_close(Box::new(move || {
        println!("Client: Data channel closed");
        Box::pin(async {})
    }));

    data_channel.on_open(Box::new(move || {
        println!("Client: Data channel opened! Type messages and press Enter to send to server.");
        
        let d2 = Arc::clone(&d1);
        tokio::spawn(async move {
            let stdin = tokio::io::stdin();
            let mut reader = tokio::io::BufReader::new(stdin);
            let mut line = String::new();
            
            loop {
                line.clear();
                match reader.read_line(&mut line).await {
                    std::io::Result::Ok(0) => break, // EOF
                    std::io::Result::Ok(_) => {
                        let message = line.trim();
                        if !message.is_empty() {
                            println!("Client: Sending '{message}'");
                            if let Err(e) = d2.send_text(message.to_string()).await {
                                println!("Client: Failed to send message: {}", e);
                                break;
                            }
                        }
                    }
                    Err(e) => {
                        println!("Client: Error reading input: {}", e);
                        break;
                    }
                }
            }
        });

        Box::pin(async {})
    }));

    // Handle incoming messages
    data_channel.on_message(Box::new(move |msg: DataChannelMessage| {
        let msg_str = String::from_utf8(msg.data.to_vec()).unwrap();
        println!("Client: Received message from server: '{msg_str}'");
        Box::pin(async {})
    }));

    // Create offer
    let offer = peer_connection.create_offer(None).await?;

    // Create channel for ICE gathering completion
    let mut gather_complete = peer_connection.gathering_complete_promise().await;

    // Set local description
    peer_connection.set_local_description(offer).await?;

    // Wait for ICE gathering to complete
    let _ = gather_complete.recv().await;

    // Get the complete offer with ICE candidates
    let local_desc = peer_connection.local_description().await
        .ok_or_else(|| anyhow::anyhow!("Failed to get local description"))?;

    // Encode and send offer to server
    let json_str = serde_json::to_string(&local_desc)?;
    let encoded_offer = signal::encode(&json_str);
    
    println!("Client: Sending offer to server and waiting for answer...");
    let answer_base64 = send_offer_to_server(server_url, &encoded_offer).await?;
    
    // Decode the answer received from HTTP response
    let answer_json = signal::decode(&answer_base64)?;
    let answer = serde_json::from_str::<RTCSessionDescription>(&answer_json)?;
    println!("Client: Received and decoded SDP answer from server");
    
    // Set remote description (server's answer)
    peer_connection.set_remote_description(answer).await?;
    
    println!("Client: Connection established, waiting for data channel to open...");
    println!("Client: Press ctrl-c to stop");
    
    tokio::select! {
        _ = done_rx.recv() => {
            println!("Client: Received done signal!");
        }
        _ = tokio::signal::ctrl_c() => {
            println!("Client: Shutting down...");
        }
    };

    peer_connection.close().await?;
    println!("Client: Connection closed");
    
    Ok(())
}

async fn send_offer_to_server(server_url: &str, encoded_offer: &str) -> Result<String> {
    let client = hyper::Client::new();
    
    let uri: hyper::Uri = format!("{}/sdp", server_url).parse()?;
    
    let req = hyper::Request::builder()
        .method(hyper::Method::POST)
        .uri(uri)
        .header("content-type", "text/plain")
        .body(hyper::Body::from(encoded_offer.to_owned()))?;

    println!("Client: Sending offer to server...");
    let resp = client.request(req).await?;
    
    if resp.status() == hyper::StatusCode::REQUEST_TIMEOUT {
        return Err(anyhow::anyhow!("Server timeout - answer not generated in time"));
    }
    
    if resp.status() != hyper::StatusCode::OK {
        return Err(anyhow::anyhow!("Server responded with status: {}", resp.status()));
    }
    
    // Get the answer from HTTP response body
    let body_bytes = hyper::body::to_bytes(resp.into_body()).await?;
    let answer = String::from_utf8(body_bytes.to_vec())?;
    
    if answer.trim().is_empty() {
        return Err(anyhow::anyhow!("Received empty answer from server"));
    }
    
    println!("Client: Received SDP answer from server via HTTP");
    Ok(answer.trim().to_owned())
}