mod client;
mod server;

use client::{connect_and_send, wait_for_server};
use server::{cleanup_socket, start_server};

#[tokio::main]
async fn main() {
    let server_handle = tokio::spawn(async {
        if let Err(e) = start_server().await {
            eprintln!("Server error: {}", e);
        }
    });

    if let Err(e) = wait_for_server(10).await {
        eprintln!("Failed to connect to server: {}", e);
        server_handle.abort();
        return;
    }

    let response = match connect_and_send("ping").await {
        Ok(resp) => resp,
        Err(e) => {
            eprintln!("Client error: {}", e);
            server_handle.abort();
            cleanup_socket().await;
            return;
        }
    };

    println!("Client received: {}", response);
    assert_eq!(response, "pong", "Expected 'pong' but got '{}'", response);

    let response2 = connect_and_send("hello").await.unwrap();
    println!("Client received: {}", response2);
    assert_eq!(
        response2, "echo: hello",
        "Expected 'echo: hello' but got '{}'",
        response2
    );

    server_handle.abort();
    cleanup_socket().await;

    println!("All tests passed!");
}
