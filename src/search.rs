use crate::engines::{Engine, Hit};
use crate::rank::{Ranked, merge};
use futures::future::join_all;
use std::time::Duration;

pub struct Outcome {
    pub results: Vec<Ranked>,
    pub failures: Vec<(&'static str, String)>,
}

pub fn build_client() -> reqwest::Result<reqwest::Client> {
    reqwest::Client::builder()
        // Wikipedia and crates.io require a User-Agent that identifies you.
        // Put your own repository URL here.
        .user_agent("my-metasearch/0.1 (https://github.com/YOUR-NAME/metasearch)")
        .timeout(Duration::from_secs(3)) // SearXNG's default too
        .build()
}

async fn ask(
    client: &reqwest::Client,
    engine: Engine,
    query: &str,
) -> Result<Vec<Hit>, Box<dyn std::error::Error + Send + Sync>> {
    let response = client.get(engine.request_url(query)).send().await?;
    let body = response.error_for_status()?.text().await?;
    Ok(engine.parse(&body)?)
}

/// Ask every engine at once. One broken engine must never break the page.
pub async fn search(client: &reqwest::Client, query: &str) -> Outcome {
    let answers = join_all(
        Engine::ALL
            .iter()
            .map(|&engine| async move { (engine.name(), ask(client, engine, query).await) }),
    )
    .await;

    let mut lists = vec![];
    let mut failures = vec![];
    for (name, answer) in answers {
        match answer {
            Ok(hits) => lists.push((name, hits)),
            Err(error) => failures.push((name, error.to_string())),
        }
    }
    Outcome { results: merge(lists), failures }
}
