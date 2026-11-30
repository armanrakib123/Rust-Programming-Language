//! # 019: Async Streams (`tokio_stream::Stream` / `tokio::sync::mpsc::ReceiverStream`)
//!
//! ## Cargo.toml Dependency:
//! ```toml
//! [dependencies]
//! tokio = { version = "1", features = ["full"] }
//! tokio-stream = "0.1"
//! ```
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - `Iterator` হলো synchronous pull (`Option<T>`), আর **`Stream`** হলো তার asynchronous সমতুল্য
//!   (`Poll<Option<T>>`)!
//! - gRPC server-streaming, Kafka consumer stream, Server-Sent Events (SSE), এবং paginated DB
//!   cursors-এ Stream ব্যবহৃত হয়।

use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tokio_stream::StreamExt;

#[tokio::main]
async fn main() {
    let (tx, rx) = mpsc::channel(8);

    tokio::spawn(async move {
        for i in 1..=5 {
            let _ = tx.send(i * 10).await;
        }
    });

    // Receiver-কে একটি Async Stream-এ রূপান্তর করে filter/map/next চালানো যায়
    let mut stream = ReceiverStream::new(rx).filter(|&v| v >= 20).map(|v| v + 1);

    while let Some(item) = stream.next().await {
        println!("Stream item: {}", item);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `Stream::next(&mut self)` কল করার জন্য stream-কে `Unpin` হতে হয়; `async-stream` বা
//    `futures::stream` ব্যবহার করলে প্রয়োজনে `tokio::pin!(stream);` করে নেবেন।
