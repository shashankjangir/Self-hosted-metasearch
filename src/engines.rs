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
