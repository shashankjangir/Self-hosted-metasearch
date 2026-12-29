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
