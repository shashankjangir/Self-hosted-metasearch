mod engines;
mod page;
mod rank;
mod search;

use axum::{
    Router,
    extract::{Query, State},
    response::Html,
    routing::get,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Params {
    #[serde(default)]
    q: String,
}

async fn home() -> Html<String> {
    Html(page::render("", None))
}

async fn results(
    State(client): State<reqwest::Client>,
    Query(params): Query<Params>,
) -> Html<String> {
    let query = params.q.trim();
    if query.is_empty() {
        return home().await;
    }
    let outcome = search::search(&client, query).await;
    Html(page::render(query, Some(&outcome)))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = Router::new()
        .route("/", get(home))
        .route("/search", get(results))
        .with_state(search::build_client()?);

    // 127.0.0.1 means only this computer can reach it.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("open http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
