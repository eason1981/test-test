use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};
use tokio::net::UnixStream;

use crate::server::{SOCKET_PATH, cleanup_socket, start_server};

pub async fn connect_and_send(msg: &str) -> Result<String, Box<dyn std::error::Error>> {
    let mut stream = UnixStream::connect(SOCKET_PATH).await?;

    stream.write_all(msg.as_bytes()).await?;
    stream.write_all(b"\n").await?;
    stream.flush().await?;

    let mut reader = tokio::io::BufReader::new(&mut stream);
    let mut response = String::new();
    reader.read_line(&mut response).await?;

    Ok(response.trim().to_string())
}

pub async fn wait_for_server(max_retries: u32) -> Result<(), Box<dyn std::error::Error>> {
    for _ in 0..max_retries {
        if UnixStream::connect(SOCKET_PATH).await.is_ok() {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    Err("Server not available".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_ping_pong() {
        let server_handle = tokio::spawn(async {
            start_server().await.unwrap();
        });

        wait_for_server(10).await.unwrap();

        let response = connect_and_send("ping").await.unwrap();
        assert_eq!(response, "pong");

        server_handle.abort();
        cleanup_socket().await;
    }

    #[tokio::test]
    async fn test_echo() {
        let server_handle = tokio::spawn(async {
            start_server().await.unwrap();
        });

        wait_for_server(10).await.unwrap();

        let response = connect_and_send("hello").await.unwrap();
        assert_eq!(response, "echo: hello");

        server_handle.abort();
        cleanup_socket().await;
    }
}
