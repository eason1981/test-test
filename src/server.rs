use std::path::Path;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};
use tokio::net::UnixListener;

pub const SOCKET_PATH: &str = "/tmp/test-socket.sock";

pub async fn start_server() -> Result<(), Box<dyn std::error::Error>> {
    let path = Path::new(SOCKET_PATH);

    if path.exists() {
        let _ = std::fs::remove_file(path);
    }

    let listener = UnixListener::bind(path)?;

    println!("Server listening on {}", SOCKET_PATH);

    loop {
        match listener.accept().await {
            Ok((mut stream, _)) => {
                println!("Client connected");

                let mut reader = tokio::io::BufReader::new(&mut stream);
                let mut line = String::new();

                match reader.read_line(&mut line).await {
                    Ok(0) => {
                        println!("Client disconnected");
                    }
                    Ok(_) => {
                        let msg = line.trim();
                        println!("Received: {}", msg);

                        let response = if msg == "ping" {
                            "pong"
                        } else {
                            &format!("echo: {}", msg)
                        };
                        stream.write_all(response.as_bytes()).await?;
                        stream.flush().await?;
                        println!("Sent response: {}", response);
                    }
                    Err(e) => {
                        eprintln!("Failed to read from client: {}", e);
                    }
                }
            }
            Err(e) => {
                eprintln!("Accept error: {}", e);
                break;
            }
        }
    }

    Ok(())
}

pub async fn cleanup_socket() {
    let path = Path::new(SOCKET_PATH);
    if path.exists() {
        let _ = std::fs::remove_file(path);
    }
}
