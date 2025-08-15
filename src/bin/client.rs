use anyhow::Result;
use webrtcit::client;

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    
    let server_url = if args.len() > 1 {
        args[1].clone()
    } else {
        "http://127.0.0.1:9765".to_string()
    };

    println!("Connecting to WebRTC server at: {}", server_url);
    
    client::run_client(&server_url).await?;
    
    Ok(())
}