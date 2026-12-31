# Build your own metasearch engine in Rust

Facts checked on 2026-12-29; sources are in [research.md](research.md). Setup steps updated on 2026-12-31.

## 1. What you are building

| Term | Meaning | Example |
|---|---|---|
| Browser | Fetches and draws web pages | Chrome, Firefox |
| Search engine | Crawls the web and searches its own index | Google, Brave Search |
| **Metasearch engine** | Has no index. Sends your query to several engines, then merges the answers | **SearXNG** |

This guide builds a metasearch engine and adds it to your browser as a search provider. (For a browser written in Rust, look at [Tauri](https://github.com/tauri-apps/tauri) for a shell around an existing engine, or [Servo](https://github.com/servo/servo) for an engine.)

## 2. The open-source projects

The one to run first is [searxng/searxng](https://github.com/searxng/searxng) (Python, AGPL-3.0, about 41,000 stars, active).

Many tutorials use `searxng/searxng-docker`. That repository is **archived**; the Compose file now lives in the main repository.

Rust projects to read:

| Project | Why read it | Watch out |
|---|---|---|
| [SoSearch](https://github.com/NetLops/SoSearch) | Smallest, one sitting | Scrapers only, non-commercial licence |
| [metasearch2](https://github.com/mat-1/metasearch2) | Best to study; start with `src/engines/ranking.rs` | Heavy use of macros |
| [websurfx](https://github.com/neon-mmd/websurfx) | Full product with caching and themes | Large |
| [RustXNG](https://github.com/RustXNG/RustXNG) | Most starred Rust one found | Very large; read last |

Read these after you build your own version (section 5). They are easier to follow then.

## 3. Set up your machine

Everything runs inside Ubuntu on WSL (Linux inside Windows), which avoids installing Visual Studio's build tools.

**3.1 Install or repair WSL.** On this project's PC, WSL failed with `Class not registered`. Microsoft has no official fix for that error, but reinstalling WSL 3.0.5 cleared it. In PowerShell **as administrator**:

```powershell
winget install --id Microsoft.WSL -e
```

Restart Windows, then in an administrator PowerShell again:

```powershell
wsl --install -d Ubuntu
```

If `winget` times out (`0x80072ee2`) or the error is still there, install `wsl.<version>.x64.msi` from the [WSL releases page](https://github.com/microsoft/WSL/releases/latest) and restart. The MSI is what worked here.

If `wsl -l -v` then lists no distributions, run the Ubuntu command again.

**3.2 Install Docker Engine.** Run in the Ubuntu terminal, from [Docker's Ubuntu page](https://docs.docker.com/engine/install/ubuntu/):

```bash
sudo apt update
sudo apt install ca-certificates curl
sudo install -m 0755 -d /etc/apt/keyrings
sudo curl -fsSL https://download.docker.com/linux/ubuntu/gpg -o /etc/apt/keyrings/docker.asc
sudo chmod a+r /etc/apt/keyrings/docker.asc
sudo tee /etc/apt/sources.list.d/docker.sources <<END
Types: deb
URIs: https://download.docker.com/linux/ubuntu
Suites: $(. /etc/os-release && echo "${UBUNTU_CODENAME:-$VERSION_CODENAME}")
Components: stable
Architectures: $(dpkg --print-architecture)
Signed-By: /etc/apt/keyrings/docker.asc
END
sudo apt update
sudo apt install docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin
sudo usermod -aG docker $USER
```

Run `wsl --shutdown` in PowerShell and reopen Ubuntu so the new group applies, then check with `docker run hello-world`.

**3.3 Install Rust** in Ubuntu, using the command from [rustup.rs](https://rustup.rs):

```bash
sudo apt install build-essential
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Keep the code in your Linux home folder (`~/metasearch`), not under `/mnt/d`: builds are much faster there. VS Code's WSL extension opens it directly.

## 4. Run SearXNG first

SearXNG gives you a working search engine now, and something to compare your own with later.

```bash
mkdir -p ~/searxng/core-config && cd ~/searxng
curl -fsSL \
  -O https://raw.githubusercontent.com/searxng/searxng/master/container/docker-compose.yml \
  -O https://raw.githubusercontent.com/searxng/searxng/master/container/.env.example
cp -i .env.example .env
echo 'SEARXNG_HOST=127.0.0.1' >> .env
docker compose up -d
docker compose logs -f core
```

Without the `SEARXNG_HOST` line, the port is opened on all network interfaces. Open <http://localhost:8080>.

**Turn on JSON output.** The first start creates `core-config/settings.yml` with a random secret key. Add this to it (you may need `sudo`):

```yaml
search:
  formats:
    - html
    - json
```

```bash
docker compose restart core
curl 'http://localhost:8080/search?q=rust&format=json'
```

A `403` means JSON is still off.

**Add it to your browser.** In Chrome: Settings > Search engine > Manage search engines and site search > Site search > Add. Use this URL, then choose Make default from its menu:

```
http://localhost:8080/search?q=%s
```

SearXNG can't run while Ubuntu is closed, so open Ubuntu after restarting the PC.

**Worth understanding:**

- What the two services do. `core` is SearXNG. `valkey` is a store used by the rate limiter, which is off by default.
- Why results sometimes go missing: an engine that answers 403 or 429 is suspended for 180 seconds, and one that shows a CAPTCHA for an hour.
- What privacy you really get: upstream engines don't see your browser or cookies, but on a home setup they still see your home IP address.

## 5. Build your own in Rust

### 5.1 Learn just enough Rust

Read [The Rust Book](https://doc.rust-lang.org/book/) chapters 1 to 11 and chapter 17 (async), then the [Tokio tutorial](https://tokio.rs/tokio/tutorial) up to "Spawning". Do the [Rustlings](https://github.com/rust-lang/rustlings) exercises alongside. Learn the rest when you need it.

### 5.2 The design

```
browser -> axum route -> ask all engines at once -> parse each -> merge + score -> HTML
           main.rs       search.rs                  engines.rs    rank.rs         page.rs
```

In SearXNG, an engine never touches the network, and this design copies that. Each engine has two plain functions: *query to URL* and *response body to results*. So you can test every engine offline, with saved text.

### 5.3 Create the project

```bash
cargo new ~/metasearch && cd ~/metasearch
cargo add axum serde_json futures url reqwest
cargo add tokio --features full
cargo add serde --features derive
```

Type the files in yourself rather than pasting. Work in the order below and run `cargo test` after each file. Add its `mod` line to `main.rs` first, or it won't be compiled.

### 5.4 `src/engines.rs`: the engines

These three have free, official, keyless JSON APIs, so there is nothing to scrape.

```rust
use serde::Deserialize;
use url::Url;

/// One hit, in the same shape no matter which engine it came from.
#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    pub title: String,
    pub url: String,
    pub snippet: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Engine {
    Wikipedia,
    HackerNews,
    CratesIo,
}

impl Engine {
    pub const ALL: [Engine; 3] = [Engine::Wikipedia, Engine::HackerNews, Engine::CratesIo];

    pub fn name(self) -> &'static str {
        match self {
            Engine::Wikipedia => "wikipedia",
            Engine::HackerNews => "hackernews",
            Engine::CratesIo => "crates.io",
        }
    }

    /// Step 1 of the contract: turn a query into a URL. No network here.
    pub fn request_url(self, query: &str) -> Url {
        let (base, params) = match self {
            Engine::Wikipedia => (
                "https://en.wikipedia.org/w/api.php",
                vec![
                    ("action", "query"),
                    ("list", "search"),
                    ("format", "json"),
                    ("srlimit", "10"),
                    ("srsearch", query),
                ],
            ),
            Engine::HackerNews => (
                "https://hn.algolia.com/api/v1/search",
                vec![("tags", "story"), ("hitsPerPage", "10"), ("query", query)],
            ),
            Engine::CratesIo => (
                "https://crates.io/api/v1/crates",
                vec![("per_page", "10"), ("q", query)],
            ),
        };
        // parse_with_params also escapes spaces, & and so on.
        Url::parse_with_params(base, params).expect("base URLs are valid constants")
    }

    /// Step 2 of the contract: turn a response body into hits. No network here either,
    /// which is why the tests below can run offline.
    pub fn parse(self, body: &str) -> Result<Vec<Hit>, serde_json::Error> {
        match self {
            Engine::Wikipedia => parse_wikipedia(body),
            Engine::HackerNews => parse_hackernews(body),
            Engine::CratesIo => parse_crates(body),
        }
    }
}

fn parse_wikipedia(body: &str) -> Result<Vec<Hit>, serde_json::Error> {
    #[derive(Deserialize)]
    struct Response {
        query: Query,
    }
    #[derive(Deserialize)]
    struct Query {
        search: Vec<Page>,
    }
    #[derive(Deserialize)]
    struct Page {
        title: String,
        pageid: u64,
        snippet: String,
    }

    let response: Response = serde_json::from_str(body)?;
    Ok(response
        .query
        .search
        .into_iter()
        .map(|p| Hit {
            title: p.title,
            url: format!("https://en.wikipedia.org/?curid={}", p.pageid),
            snippet: html_to_text(&p.snippet),
        })
        .collect())
}

fn parse_hackernews(body: &str) -> Result<Vec<Hit>, serde_json::Error> {
    #[derive(Deserialize)]
    struct Response {
        hits: Vec<Story>,
    }
    #[derive(Deserialize)]
    struct Story {
        #[serde(rename = "objectID")]
        object_id: String,
        title: String,
        url: Option<String>, // "Ask HN" posts have no external URL
        num_comments: Option<u32>,
    }

    let response: Response = serde_json::from_str(body)?;
    Ok(response
        .hits
        .into_iter()
        .map(|s| Hit {
            url: s.url.unwrap_or_else(|| {
                format!("https://news.ycombinator.com/item?id={}", s.object_id)
            }),
            title: s.title,
            snippet: format!("{} comments on Hacker News", s.num_comments.unwrap_or(0)),
        })
        .collect())
}

fn parse_crates(body: &str) -> Result<Vec<Hit>, serde_json::Error> {
    #[derive(Deserialize)]
    struct Response {
        crates: Vec<Crate>,
    }
    #[derive(Deserialize)]
    struct Crate {
        name: String,
        description: Option<String>,
    }

    let response: Response = serde_json::from_str(body)?;
    Ok(response
        .crates
        .into_iter()
        .map(|c| Hit {
            url: format!("https://crates.io/crates/{}", c.name),
            title: c.name,
            snippet: c.description.unwrap_or_default(),
        })
        .collect())
}

/// Wikipedia snippets contain tags such as <span class="searchmatch">.
fn html_to_text(html: &str) -> String {
    let mut text = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => text.push(c),
            _ => {}
        }
    }
    text.replace("&quot;", "\"")
        .replace("&#039;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&") // last, so "&amp;lt;" is not decoded twice
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_is_escaped() {
        let url = Engine::HackerNews.request_url("a b&c");
        assert!(url.as_str().ends_with("query=a+b%26c"));
    }

    #[test]
    fn wikipedia_snippet_loses_its_html() {
        let body = r#"{"query":{"search":[{"title":"Rust","pageid":26477,
            "snippet":"<span class=\"searchmatch\">Rust</span> is &quot;iron oxide&quot;"}]}}"#;
        let hits = Engine::Wikipedia.parse(body).unwrap();
        assert_eq!(hits[0].url, "https://en.wikipedia.org/?curid=26477");
        assert_eq!(hits[0].snippet, "Rust is \"iron oxide\"");
    }

    #[test]
    fn hackernews_without_url_links_to_the_discussion() {
        let body = r#"{"hits":[{"objectID":"42","title":"Ask HN: Rust?","num_comments":7}]}"#;
        let hits = Engine::HackerNews.parse(body).unwrap();
        assert_eq!(hits[0].url, "https://news.ycombinator.com/item?id=42");
    }

    #[test]
    fn crates_description_may_be_null() {
        let body = r#"{"crates":[{"name":"axum","description":null}]}"#;
        let hits = Engine::CratesIo.parse(body).unwrap();
        assert_eq!(hits[0].snippet, "");
    }

    #[test]
    fn unexpected_body_is_an_error_not_a_panic() {
        assert!(Engine::Wikipedia.parse("<html>blocked</html>").is_err());
    }
}
```

### 5.5 `src/rank.rs`: merge and score

SearXNG's formula is `n x (1/p1 + 1/p2 + ...)`, where `n` is how many engines found the page and `p` is its position in each. A page ranked 1st and 3rd scores `2 x (1 + 1/3) = 2.67`; a page ranked 1st by a single engine scores 1. Agreement wins.

```rust
use crate::engines::Hit;
use std::collections::HashMap;
use url::Url;

/// A merged result: one page, plus every engine that found it.
#[derive(Debug, Clone)]
pub struct Ranked {
    pub hit: Hit,
    pub engines: Vec<&'static str>,
    pub positions: Vec<usize>, // 1 = first place
}

impl Ranked {
    /// SearXNG's normal-priority formula with every engine weight set to 1:
    /// n * (1/p1 + 1/p2 + ... + 1/pn)
    pub fn score(&self) -> f64 {
        let n = self.positions.len() as f64;
        n * self.positions.iter().map(|&p| 1.0 / p as f64).sum::<f64>()
    }
}

/// Two URLs with the same key count as the same page.
fn dedup_key(raw: &str) -> String {
    let Ok(url) = Url::parse(raw) else {
        return raw.to_string();
    };
    let host = url.host_str().unwrap_or("");
    let host = host.strip_prefix("www.").unwrap_or(host);
    let port = url.port().map(|p| format!(":{p}")).unwrap_or_default();
    let path = url.path().trim_end_matches('/');
    let query = url.query().unwrap_or("");
    format!("{host}{port}{path}?{query}") // scheme and #fragment are ignored
}

pub fn merge(lists: Vec<(&'static str, Vec<Hit>)>) -> Vec<Ranked> {
    let mut by_url: HashMap<String, Ranked> = HashMap::new();

    for (engine, hits) in lists {
        for (index, hit) in hits.into_iter().enumerate() {
            let entry = by_url.entry(dedup_key(&hit.url)).or_insert_with(|| Ranked {
                hit: hit.clone(),
                engines: vec![],
                positions: vec![],
            });
            if entry.engines.contains(&engine) {
                continue; // same page twice from one engine: keep its best position
            }
            entry.engines.push(engine);
            entry.positions.push(index + 1);
            if hit.snippet.len() > entry.hit.snippet.len() {
                entry.hit.snippet = hit.snippet;
            }
        }
    }

    let mut ranked: Vec<Ranked> = by_url.into_values().collect();
    // Highest score first; ties are broken by URL so the order never changes between runs.
    ranked.sort_by(|a, b| {
        b.score()
            .total_cmp(&a.score())
            .then_with(|| a.hit.url.cmp(&b.hit.url))
    });
    ranked
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(url: &str) -> Hit {
        Hit { title: url.into(), url: url.into(), snippet: String::new() }
    }

    #[test]
    fn agreement_between_engines_wins() {
        let merged = merge(vec![
            ("one", vec![hit("https://only-one.com"), hit("https://www.both.com/")]),
            ("two", vec![hit("https://only-two.com"), hit("http://both.com")]),
        ]);
        assert_eq!(merged.len(), 3);
        assert_eq!(merged[0].engines, ["one", "two"]);
        assert_eq!(merged[0].score(), 2.0); // 2 * (1/2 + 1/2)
        assert_eq!(merged[1].score(), 1.0); // 1 * (1/1)
    }

    #[test]
    fn different_query_strings_are_different_pages() {
        let merged = merge(vec![("one", vec![hit("https://a.com/?id=1"), hit("https://a.com/?id=2")])]);
        assert_eq!(merged.len(), 2);
    }
}
```

### 5.6 `src/search.rs`: ask everyone at once

`join_all` runs the requests concurrently, so the page takes as long as the slowest engine, not the sum. Failures are collected and shown, never fatal.

Replace `YOUR-NAME` before running: Wikimedia allows 10 requests a minute to unidentified clients and 200 with a proper User-Agent.

```rust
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
```

### 5.7 `src/page.rs`: safe HTML

```rust
use crate::search::Outcome;

/// Everything that came from outside (query, titles, URLs) goes through here.
/// Skip it once and a malicious result title can run JavaScript in your page.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn render(query: &str, outcome: Option<&Outcome>) -> String {
    let q = escape(query);
    let mut html = format!(
        r#"<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width">
<title>{q} - my metasearch</title>
<style>body{{max-width:45rem;margin:2rem auto;padding:0 1rem;font-family:sans-serif}}</style>
<form action="/search"><input name="q" value="{q}" aria-label="Search" autofocus>
<button>Search</button></form>"#
    );

    if let Some(outcome) = outcome {
        for (engine, error) in &outcome.failures {
            html += &format!("<p><small>{engine} failed: {}</small></p>", escape(error));
        }
        for result in &outcome.results {
            // Never link to javascript: or data: URLs.
            if !result.hit.url.starts_with("https://") && !result.hit.url.starts_with("http://") {
                continue;
            }
            html += &format!(
                r#"<article><h3><a href="{}">{}</a></h3><p>{}</p><small>{} | score {:.2}</small></article>"#,
                escape(&result.hit.url),
                escape(&result.hit.title),
                escape(&result.hit.snippet),
                result.engines.join(", "),
                result.score(),
            );
        }
    }
    html
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_query_cannot_inject_html() {
        let html = render("\"><script>alert(1)</script>", None);
        assert!(!html.contains("<script>"));
    }
}
```

### 5.8 `src/main.rs`: the web server

```rust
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
```

### 5.9 Run it

```bash
cargo test
cargo run
```

Open <http://127.0.0.1:3000/search?q=tokio>. To use it from the address bar, add `http://127.0.0.1:3000/search?q=%s` to your browser as in section 4.

If you follow older tutorials, expect these errors:

- axum 0.8 paths are `/{id}`. The old `/:id` panics at startup.
- reqwest 0.13 needs `--features json` or `--features query` before `.json()` or `.query()` exist. The code above needs neither.

## 6. What to add next

In this order. Each step is one small, finished commit.

1. **GitHub engine.** `https://api.github.com/search/repositories?q=QUERY` (10 requests a minute without a key). Practises adding an engine.
2. **Stack Exchange engine.** `https://api.stackexchange.com/2.3/search/advanced?...&site=stackoverflow`. Enable reqwest's `gzip` feature, and obey the `backoff` field.
3. **Cache** with [moka](https://crates.io/crates/moka), so a repeated query doesn't call the APIs again.
4. **Suspend failing engines** for a while, like SearXNG does.
5. **Engine weights** in a config file, multiplied into the score.
6. **`/opensearch.xml`**, so browsers can discover your engine themselves.
7. **General web results** (see below).
8. **Docker Compose** (section 7).
9. **Your own index** with [tantivy](https://github.com/quickwit-oss/tantivy). At that point it is a search engine, not only a metasearch one.

### General web results

| Option | Status |
|---|---|
| Your own SearXNG's JSON endpoint | Free, easiest, good for learning |
| [Brave Search API](https://api-dashboard.search.brave.com/documentation/pricing) | $5 per 1,000 requests with $5 free credit a month. Its terms forbid caching results |
| [Mojeek](https://www.mojeek.com/services/search/web-search-api/), [Marginalia](https://about.marginalia-search.com/article/api/) | Paid; free for non-commercial use with a key |
| Google Custom Search API | **Don't.** Closed to new customers, ends 2027-01-01 |
| Bing Search API | **Gone** since 2025-08-11 |
| Scraping Google or Bing | Against their rules, blocked by CAPTCHAs, and breaks often |

## 7. Package it with Docker Compose

Inside a container the server must listen on `0.0.0.0`, so make the address configurable in `main.rs`:

```rust
let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".into());
let listener = tokio::net::TcpListener::bind(&addr).await?;
```

`Dockerfile`:

```dockerfile
FROM rust:1-bookworm AS build
WORKDIR /app
COPY . .
RUN cargo build --release --locked

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY --from=build /app/target/release/metasearch /usr/local/bin/metasearch
USER nobody
ENV BIND_ADDR=0.0.0.0:3000
CMD ["metasearch"]
```

`compose.yml`:

```yaml
services:
  metasearch:
    build: .
    restart: unless-stopped
    ports:
      - "127.0.0.1:3000:3000"
```

Put `target` in a `.dockerignore` file, then run `docker compose up -d --build`. Keep the `127.0.0.1:` prefix. A public instance would spend your API limits on strangers and needs rate limiting and HTTPS first.

## 8. Describing the project

Once section 5 runs and section 7 is done, this describes the project:

> Built a metasearch engine in Rust (axum, tokio) that queries multiple APIs concurrently, removes duplicates and ranks results by cross-engine agreement; packaged with Docker Compose.

Put it on GitHub with a README, a screenshot and passing tests. If you copy code from SearXNG, websurfx or RustXNG, your project must follow the AGPL-3.0 licence.

## 9. Claude skills that help

You already have `rust-patterns`, `rust-testing` and `docker-patterns`, which cover this project. Two optional extras passed all three security scans on skills.sh:

| Skill | Installs | Command |
|---|---|---|
| [rust-best-practices](https://skills.sh/apollographql/skills/rust-best-practices) (Apollo GraphQL) | 30.3K | `npx skills add apollographql/skills@rust-best-practices` |
| [rust-async-patterns](https://skills.sh/wshobson/agents/rust-async-patterns) (wshobson) | 24.1K | `npx skills add wshobson/agents@rust-async-patterns` |

Read a skill's `SKILL.md` before installing it.

## 10. What was tested

- **Tested:** the WSL, Docker, Rust and SearXNG steps, on Windows 11 with Ubuntu 26.04.1. All five Rust files compile on Rust 1.101.0 and the 8 unit tests pass. The three parsers also read real API responses fetched on 2026-12-29. A live search for "tokio" from the running program returned 10 results from each of the three sources.
- **Not tested:** the Docker files in section 7.
