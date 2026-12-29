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
