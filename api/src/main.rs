use poem::{ Route, Server, get, handler, listener::TcpListener, post, web::{ Json, Path}};

use crate::{request_input::{CreateWebsiteInput}, request_output::CreateWebsiteOutput};


pub mod request_input;
pub mod request_output;

#[handler]
fn status(Path(website_id): Path<String>) -> String {
    format!("hello: {}", website_id)
}


//getting json input and giving json output
#[handler]
fn create_website(Json(data): Json<CreateWebsiteInput>) -> Json<CreateWebsiteOutput>{
    let url: String = data.url;

    let response: CreateWebsiteOutput = CreateWebsiteOutput { id: url };

    return Json(response);

}
#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let app = Route::new()
                .at("/status/:website_id", get(status))
                .at( "/create_website",post(create_website)); 
    Server::new(TcpListener::bind("0.0.0.0:3005"))
        .name("hello-world")
        .run(app)
        .await
}