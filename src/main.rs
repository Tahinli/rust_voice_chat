use voice_chat::start;

#[tokio::main]
async fn main() {
    println!("Hello, world!");

    start().await;
}
