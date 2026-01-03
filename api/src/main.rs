use poem::{IntoResponse, Route, Server, get, handler, listener::TcpListener, web::Path};

#[handler]
fn status(Path(websiteId): Path<String>) -> String {
    format!("hello: {}", websiteId)
}

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let app = Route::new().at("/status/:websiteId", get(hello));
    Server::new(TcpListener::bind("0.0.0.0:3000"))
        .run(app)
        .await
}