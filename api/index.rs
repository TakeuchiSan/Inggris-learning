use buku_bahasa_inggris::route_api;
use vercel_runtime::{run, Body, Error, Request, Response};

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(handler).await
}

pub async fn handler(req: Request) -> Result<Response<Body>, Error> {
    let path = req.uri().path();
    let query = req.uri().query();

    let (status_code, json_body) = route_api(path, query);

    Ok(Response::builder()
        .status(status_code)
        .header("Content-Type", "application/json; charset=utf-8")
        .header("Access-Control-Allow-Origin", "*")
        .header("Cache-Control", "public, max-age=60, s-maxage=300")
        .body(Body::Text(json_body))?)
}
