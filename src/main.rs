use axum::{Router, routing::get, response::Json};
use serde::{Serialize};

#[derive(Serialize)]
struct Message {
    status: String,
    message: String,
}

async fn get_message() -> Json<Message> {
    let message = Message {
        status: "success".to_string(),
        message: "This is a rust message".to_string(),
    };
    Json(message)
    // Or we can use the return method like 'return Json(message);'
}

async fn root() -> &'static str {
    "Hello, World!"
}

#[tokio::main]
async fn main() {
    let app: Router = Router::new().route("/", get(root)).route("/message", get(get_message));

    println!("Server running on port 3000");
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
