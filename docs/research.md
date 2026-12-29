# Research: SearXNG on Docker, and a self-built Rust metasearch engine

Checked 2026-12-29 against primary sources (official docs, repo files, crates.io, live API responses).
Star counts and "last push" come from the GitHub API that day. **Nothing was installed, run in Docker or compiled.**
Items marked **[inference]** are my conclusions from the sources. Unverified items are collected at the end.

---

## 1. SearXNG: install and use

| Fact | Value |
|---|---|
| Repo | https://github.com/searxng/searxng |
| Stars / language / license | 40,947 / Python / AGPL-3.0 |
| Last push | 2026-12-29, not archived |
| Releases | No GitHub releases or tags returned by the API; versions are container tags such as `2026.3.25-541c6c3cb` ([.env.example](https://github.com/searxng/searxng/blob/master/container/.env.example)) |

**`searxng/searxng-docker` is archived** (last push 2026-03-28). Its README says it is superseded and points to the main repo's docs: https://github.com/searxng/searxng-docker. Tutorials that clone it, edit a `Caddyfile` or use a `searxng/` config folder are outdated.

### Official Compose commands (Linux, WSL2 or Git Bash)
Source: https://docs.searxng.org/admin/installation-docker.html ([rst](https://github.com/searxng/searxng/blob/master/docs/admin/installation-docker.rst))

```sh
mkdir -p ./searxng/core-config/
cd ./searxng/
curl -fsSL \
    -O https://raw.githubusercontent.com/searxng/searxng/master/container/docker-compose.yml \
    -O https://raw.githubusercontent.com/searxng/searxng/master/container/.env.example
cp -i .env.example .env
docker compose up -d
```

Then edit `core-config/settings.yml`. Management:

```sh
docker compose ps
docker compose logs -f core
docker compose down
docker compose pull          # update: down, pull, up -d
```

Linux Docker users also need `sudo usermod -aG docker $USER` and a new session (same page).

### Exact compose file
Source: https://github.com/searxng/searxng/blob/master/container/docker-compose.yml

```yaml
name: searxng

services:
  core:
    container_name: searxng-core
    image: docker.io/searxng/searxng:${SEARXNG_VERSION:-latest}
    restart: always
    ports:
      - ${SEARXNG_HOST:+${SEARXNG_HOST}:}${SEARXNG_PORT:-8080}:${SEARXNG_PORT:-8080}
    env_file: ./.env
    volumes:
      - ./core-config/:/etc/searxng/:Z
      - core-data:/var/cache/searxng/

  valkey:
    container_name: searxng-valkey
    image: docker.io/valkey/valkey:9-alpine
    command: valkey-server --save 300 1 --save 60 1000 --loglevel warning
    restart: always
    volumes:
      - valkey-data:/data/

volumes:
  core-data:
  valkey-data:
```

- URL: `http://localhost:8080` by default.
- `.env.example` has only three commented variables: `SEARXNG_VERSION`, `SEARXNG_HOST`, `SEARXNG_PORT`.
- `.env` must exist because `env_file: ./.env` references it.
- With `SEARXNG_HOST` unset, the port is published on all interfaces. For a private setup put `SEARXNG_HOST=127.0.0.1` in `.env`. **[inference from the ports line]**
- The non-Compose `docker run` example in the docs uses host port 8888, and `settings.yml` also says 8888. The container listens on 8080 (`GRANIAN_PORT`, [Dockerfile](https://github.com/searxng/searxng/blob/master/container/Dockerfile)).

### secret_key
On first start, if `/etc/searxng/settings.yml` is missing, the [entrypoint](https://github.com/searxng/searxng/blob/master/container/entrypoint.sh) copies a template and replaces `ultrasecretkey` with a random value. The default flow needs no manual key.
If you create `settings.yml` yourself **before** the first start, that replacement is skipped, so set your own key. SearXNG logs an error and exits if it is still `ultrasecretkey` ([webapp.py](https://github.com/searxng/searxng/blob/master/searx/webapp.py)). `$SEARXNG_SECRET` overrides it ([server settings](https://docs.searxng.org/admin/settings/settings_server.html)).

The generated file ([template](https://github.com/searxng/searxng/blob/master/container/settings.template.yml)):

```yaml
use_default_settings: true
server:
  secret_key: "<random>"
  image_proxy: true
```

### Valkey and the limiter
- Defaults are `server.limiter: false` and `valkey.url: false` ([settings.yml](https://github.com/searxng/searxng/blob/master/searx/settings.yml)). The Compose file starts Valkey but neither it nor the template sets the URL, so Valkey is unused until configured. **[inference]**
- The limiter needs Valkey ([limiter docs](https://docs.searxng.org/admin/searx.limiter.html)). To enable:

```yaml
server:
  limiter: true
valkey:
  url: valkey://valkey:6379/0    # hostname: valkey or searxng-valkey
```

- The limiter blocks API clients. It rejects User-Agents starting with `curl`, `python-requests` etc. ([http_user_agent.py](https://github.com/searxng/searxng/blob/master/searx/botdetection/http_user_agent.py)) and `/search` requests whose `Accept` lacks `text/html` ([http_accept.py](https://github.com/searxng/searxng/blob/master/searx/botdetection/http_accept.py)), with "too many requests". Leave it **off** for a localhost instance queried by your own code.

### JSON output
Default is `search.formats: [html]` only. Requesting a format that is not enabled returns **403 Forbidden** ([Search API docs](https://docs.searxng.org/dev/search_api.html); `flask.abort(403)` in webapp.py). Add to `core-config/settings.yml`:

```yaml
search:
  formats:
    - html
    - json
```

Then `docker compose restart core` and test:

```sh
curl 'http://localhost:8080/search?q=rust&format=json'
```

### Search API
Endpoints `/` and `/search`, GET (query string) or POST (form data). Source: https://docs.searxng.org/dev/search_api.html

| Param | Notes |
|---|---|
| `q` | required; passed on to engines, so `site:` works only where the engine supports it |
| `categories` | comma-separated |
| `language` | language code |
| `pageno` | default 1 |
| `time_range` | `day`, `month`, `year` |
| `format` | `json`, `csv`, `rss` |
| `safesearch` | 0, 1, 2 |

### Adding it to a browser
- SearXNG serves `/opensearch.xml` with a `text/html` URL template `.../search?q={searchTerms}` plus a suggestions URL when autocomplete is on ([template](https://github.com/searxng/searxng/blob/master/searx/templates/simple/opensearch.xml)). Default method is GET; WebKit/Chromium user agents are always given GET.
- Manual URL for any browser: `http://localhost:8080/search?q=%s`
- **Chrome:** Settings > Search engine > Manage search engines and site search > Site search > Add. Fill name, shortcut and the URL with `%s`, then More > Make default ([Google help](https://support.google.com/chrome/answer/95426)).
- **Edge:** run a search on the site first, then Settings > Address bar and search, and pick it from the list ([Microsoft help](https://support.microsoft.com/en-us/microsoft-edge/change-your-default-search-engine-in-microsoft-edge-cccaf51c-a4df-a43e-8036-d4d2c527a791)).
- **Firefox:** supports OpenSearch ([MDN](https://developer.mozilla.org/en-US/docs/Web/XML/Guides/OpenSearch)). Exact menu steps not verified (Mozilla's help site blocked automated fetching).

---

## 2. SearXNG architecture, from source

### Flow
1. `searx/webapp.py` handles `/search`.
2. `searx/search/__init__.py` picks engines and starts **one thread per engine**.
3. Each thread runs `request()`, the HTTP call, then `response()`.
4. `searx/results.py` merges into a `ResultContainer`, scores and sorts.

### Engines
One Python file per engine in [`searx/engines/`](https://github.com/searxng/searxng/tree/master/searx/engines) (257 `.py` files, including helpers and demos). `settings.yml` has 361 configured `- name:` entries; many share a module and many are off by default. Useful files to compare with your Rust version: `wikipedia.py`, `hackernews.py`, `stackexchange.py`, `github.py`, `crates.py`, `braveapi.py`, `marginalia.py`, `demo_online.py`.

### Engine contract
Source: https://docs.searxng.org/dev/engines/engine_overview.html

```python
categories = ["it"]; paging = True; time_range_support = True   # module metadata

def request(query, params):   # fill params["url"], optionally method/headers/data/cookies
def response(resp):           # parse, return a list of results
```

The engine never does I/O itself; the processor does. That makes parsing testable with saved responses. Input `params` include `pageno`, `safesearch`, `time_range`, `searxng_locale`. An empty `params["url"]` means "skip".

### Merging
Source: [results.py](https://github.com/searxng/searxng/blob/master/searx/results.py), [result_types/_base.py](https://github.com/searxng/searxng/blob/master/searx/result_types/_base.py)

- **Duplicate key:** hash of `template | netloc | path | params | query | fragment | img_src`. The **scheme is ignored** (http and https merge). `www.`, trailing slashes and tracking parameters are not normalised in this key.
- **On merge:** keep the longer title and longer content, union the engine names, prefer the secure scheme, append the new position.

### Exact scoring formula

```python
def calculate_score(result, priority):
    weight = 1.0
    for result_engine in result['engines']:
        if hasattr(searx.engines.engines.get(result_engine), 'weight'):
            weight *= float(searx.engines.engines[result_engine].weight)
    weight *= len(result['positions'])
    score = 0
    for position in result['positions']:
        if priority == 'low':
            continue
        if priority == 'high':
            score += weight
        else:
            score += weight / position
    return score
```

As maths, for a result found at positions p1..pn (1-based) by engines E:

```
W     = n * product(weight_e for e in E)
score = W * sum(1 / p_i)     normal priority
score = W * n                priority "high"
score = 0                    priority "low"
```

Worked example, all weights 1: ranked 1st and 3rd by two engines gives `2 * (1 + 1/3) = 2.67`; ranked 1st by one engine gives `1`. Agreement is rewarded twice, through `n` and through the sum. Default weight is 1 ([engine settings](https://docs.searxng.org/admin/settings/settings_engines.html)). Priority is set by the hostnames plugin, for example.

After sorting, a second pass groups results of the same category/template (up to 8 more per group, within a distance of 20), so display order is not purely score order.

### Timeouts
Source: [search/__init__.py](https://github.com/searxng/searxng/blob/master/searx/search/__init__.py)

- `outgoing.request_timeout` default **3.0 s**, overridable per engine.
- The overall deadline is the **maximum** timeout of the selected engines, capped by `max_request_timeout` if set.
- Engines still running at the deadline are reported as unresponsive; results already collected are shown.

### Suspension after errors
Source: [abstract.py](https://github.com/searxng/searxng/blob/master/searx/search/processors/abstract.py), [online.py](https://github.com/searxng/searxng/blob/master/searx/search/processors/online.py), [raise_for_httperror.py](https://github.com/searxng/searxng/blob/master/searx/network/raise_for_httperror.py)

| Trigger | Default in `settings.yml` |
|---|---|
| Timeout, TLS or other request error | `min(max_ban_time_on_fail 120, ban_time_on_fail 5)` = 5 s |
| HTTP 402/403 | 180 s |
| HTTP 429 | 180 s |
| CAPTCHA | 3600 s |
| Cloudflare CAPTCHA | 1,296,000 s (15 days) |
| Cloudflare firewall | 86,400 s |
| reCAPTCHA | 604,800 s (7 days) |

- A suspended engine is skipped and listed as unresponsive. A success resets it.
- Parse errors (generic exceptions) are recorded but do **not** suspend.
- The generic ban does not grow: `continuous_errors` is counted but not used in the calculation.
- The docs page shows older numbers (CAPTCHA 86400, 429 3600). The table uses the live `settings.yml`.
- SearXNG's HTTP client is now `curl_cffi`, impersonating Chrome by default. That shows how hard scraping has become.

---

## 3. Rust projects

### Metasearch

| Project | Stars | License | Last push | Stack | Upstreams |
|---|---|---|---|---|---|
| [RustXNG/RustXNG](https://github.com/RustXNG/RustXNG) | 1,763 | AGPL-3.0 | 2026-12-29 | axum 0.8, reqwest 0.12, askama, scraper, tantivy | 45 keyless sources in its standard profile, more in "full" |
| [neon-mmd/websurfx](https://github.com/neon-mmd/websurfx) | 1,240 | AGPL-3.0 | 2026-12-01 | xitca-web 0.8 (**no longer actix-web**), reqwest 0.13, maud, scraper, mlua, moka | DuckDuckGo, Searx, Brave, Startpage, LibreX, Mojeek, Bing, Qwant, Wikipedia, Yahoo, SepiaSearch |
| [mat-1/metasearch2](https://github.com/mat-1/metasearch2) | 171 | CC0-1.0 | 2026-09-01 | axum 0.8, wreq 5, maud, scraper, tokio | Google, Scholar, Bing, Brave, Marginalia, RightDao, Stract, Yep, plus answer and post-search engines |
| [NetLops/SoSearch](https://github.com/NetLops/SoSearch) | 137 | CC BY-NC 4.0 | 2026-10-16 | axum 0.8, rquest 5, scraper, futures | DuckDuckGo, Brave, Yahoo |
| [MikeLuu99/metasearch-rust](https://github.com/MikeLuu99/metasearch-rust) | 119 | MIT in Cargo.toml, no LICENSE file | 2026-11-24 | axum 0.7, wreq 6 rc, moka, thiserror, wiremock | DuckDuckGo, Brave, Startpage, Yahoo, plus image engines |
| [its-zain-dev/rseek](https://github.com/its-zain-dev/rseek) | 1 | MIT | 2026-11-25 | axum 0.7, reqwest 0.12, scraper, clap | DuckDuckGo, Wikipedia, Wiby, HN, GitHub, Stack Exchange, arXiv, crates.io, npm, Wikimedia |

None is archived. Smaller finds not reviewed: SearchWala, SlopSearX, searxng-rs, PrismSearch, A3S-Lab/Search.

### Layout and suitability
- **SoSearch: the smallest** (about 16 KB in `src/`). `main.rs` (axum route), `search.rs` (concurrent fan-out), `engines/{mod,duckduckgo,brave,yahoo}.rs`, `models.rs`. One sitting to read. It has no deduplication, ranking or explicit client timeout, so those are good exercises. All engines are HTML scrapers, and the licence is non-commercial.
- **rseek: closest shape to the learner's goal** (about 147 KB). `engine/mod.rs` has a `SearchEngine` trait, an error enum and cooldowns; one file per engine; `ranker.rs`, `cache.rs`, `server/mod.rs`; mostly official JSON APIs. Caveat: 1 star, repo created 2026-11-25 with no push since that day. Read it for structure, not as proven software.
- **metasearch2: best established codebase to study.** `engines/mod.rs`, `engines/search/*`, `engines/answer/*`, `engines/postsearch/*`, `engines/ranking.rs`, `web/*`. CC0 allows free reuse. Macros in `engines/mod.rs` and `macros.rs` make it harder for a beginner. No README.
- **metasearch-rust:** good for tests (`wiremock`, `tests/api.rs`), URL normalisation (`normalizer.rs`) and caching.
- **websurfx and RustXNG:** too large for a first read. RustXNG's `src/aggregator.rs` alone is 287 KB.

**Recommended order [judgement]:** SoSearch, then rseek's `engine/mod.rs` and `ranker.rs`, then metasearch2's `ranking.rs`.

### Ranking approaches seen
- metasearch2: `sum(engine_weight * url_weight / position)` ([ranking.rs](https://github.com/mat-1/metasearch2/blob/master/src/engines/ranking.rs)).
- metasearch-rust: Reciprocal Rank Fusion, `sum(1 / (60 + rank))` ([README](https://github.com/MikeLuu99/metasearch-rust)).
- rseek: weighted RRF plus bonuses for engine agreement and query-term matches ([ranker.rs](https://github.com/its-zain-dev/rseek/blob/main/src/ranker.rs)).

### Own index (not metasearch)
- [StractOrg/stract](https://github.com/StractOrg/stract): full web search engine with its own crawler and index. 2,364 stars, AGPL-3.0, **archived**, last push 2025-03-24. stract.com returned HTTP 200 on the check date.
- [quickwit-oss/tantivy](https://github.com/quickwit-oss/tantivy): full-text search **library** inspired by Lucene. 16,655 stars, MIT, active, crate 0.27.0. The natural next step for indexing your own pages.

---

## 4. Upstream sources

### Good first engines (free, official)

| Source | Endpoint | Key | Limits and rules |
|---|---|---|---|
| Wikipedia | `https://en.wikipedia.org/w/api.php?action=query&list=search&srsearch=QUERY&format=json` | none | **New in 2026:** 10 req/min unidentified, 200 req/min with a compliant User-Agent; at most 3 concurrent requests ([rate limits](https://www.mediawiki.org/wiki/Wikimedia_APIs/Rate_limits)) |
| Hacker News | `https://hn.algolia.com/api/v1/search?query=QUERY` | none | 10,000 req/hour per IP ([API page](https://hn.algolia.com/api)) |
| Stack Exchange | `https://api.stackexchange.com/2.3/search/advanced?q=QUERY&site=stackoverflow&order=desc&sort=relevance` | optional | Live keyless response showed `quota_max: 300`; 10,000/day with a key; above 30 req/s per IP is cut off; obey the `backoff` field ([throttles](https://api.stackexchange.com/docs/throttle)). Must show Stack Exchange as the source ([terms](https://stackoverflow.com/legal/api-terms-of-use)) |
| GitHub | `https://api.github.com/search/repositories?q=QUERY` | optional | 10 req/min unauthenticated, 30 authenticated; code search needs auth, 10 req/min; max 1,000 results per search ([docs](https://docs.github.com/en/rest/search/search)) |
| crates.io | `https://crates.io/api/v1/crates?q=QUERY` | none | 1 req/s and an identifying User-Agent ([policy](https://crates.io/data-access)). A request with curl's default User-Agent returned **403**; a custom one worked |

Tested live from this machine: all five returned results.

Wikimedia [User-Agent policy](https://foundation.wikimedia.org/wiki/Policy:Wikimedia_Foundation_User-Agent_Policy): use `<client>/<version> (<contact>) <library>/<version>`, with a URL or email as contact, and never copy a browser's User-Agent. Wikipedia `snippet` fields contain HTML (`<span class="searchmatch">`), so strip or sanitise them.

### General web search

| Source | Status | Cost and terms |
|---|---|---|
| **Brave Search API** | Open | $5 per 1,000 requests, with **$5 free credit every month** (about 1,000 searches), 50 req/s, prepaid ([pricing](https://api-dashboard.search.brave.com/documentation/pricing)). `GET https://api.search.brave.com/res/v1/web/search?q=`, header `X-Subscription-Token`. Terms **forbid storing or caching results** beyond transient operational storage ([terms](https://api-dashboard.search.brave.com/terms-of-service)), so exclude it from a result cache |
| **Marginalia** | Open | `https://api2.marginalia-search.com/search?query=`, header `API-Key`. Shared key `public` "often hits a rate limit" (it returned 429 when tested). Free non-commercial key by email; data CC-BY-NC-SA 4.0 ([docs](https://about.marginalia-search.com/article/api/)) |
| **Mojeek** | Open, paid | Startup £2 per 1,000 requests, Business £3 per 1,000. Free test credit, bank card required ([page](https://www.mojeek.com/services/search/web-search-api/)) |
| **Google Custom Search JSON API** | **Closed to new customers; ends 2027-01-01** | Three days after this check. Do not build on it ([docs](https://developers.google.com/custom-search/v1/overview)) |
| **Bing Search APIs** | **Retired 2025-08-11** | Suggested replacement is Grounding with Bing Search for Azure AI Agents, not a plain results API ([notice](https://learn.microsoft.com/en-us/lifecycle/announcements/bing-search-api-retirement)) |

### Scraping Google, Bing, DuckDuckGo
Not legal advice.

- **Google:** the [terms](https://policies.google.com/terms) bar automated access that violates machine-readable instructions such as robots.txt; [robots.txt](https://www.google.com/robots.txt) disallows `/search`. The [spam policies](https://developers.google.com/search/docs/essentials/spam-policies) say scraping results without express permission violates them.
- **Bing:** the [Microsoft Services Agreement](https://www.microsoft.com/en-us/servicesagreement) prohibits circumventing access restrictions and lists "impermissible scraping" as an example.
- **DuckDuckGo:** neither the [terms](https://duckduckgo.com/terms) nor the [acceptable use policy](https://duckduckgo.com/acceptable-use) names scraping, but the policy bars interfering with or reselling the service. `duckduckgo.com/robots.txt` disallows `/html` and `/lite`; the separate host `html.duckduckgo.com` allows all. SearXNG's [engine notes](https://github.com/searxng/searxng/blob/master/searx/engines/duckduckgo.py) describe an active bot blocker. DuckDuckGo says its traditional links come largely from Bing ([help](https://duckduckgo.com/duckduckgo-help-pages/results/sources)).
- **In practice:** CAPTCHAs, 403/429s, TLS fingerprinting and selectors that break without notice. The Rust scrapers above use browser-impersonating clients (`wreq`, `rquest`) for this reason.

**Suggested path [judgement]:** Wikipedia, Hacker News, Stack Exchange, GitHub and crates.io first, then Brave for general web results. SearXNG's own JSON endpoint can also serve as an upstream while learning.

---

## 5. Rust versions (crates.io, 2026-12-29)

**Rust stable: 1.101.0** (2026-12-22), from https://static.rust-lang.org/dist/channel-rust-stable.toml

| Crate | Version | Minimum Rust | Note |
|---|---|---|---|
| tokio | 1.55.1 | 1.85 | |
| axum | 0.8.9 | 1.80 | `main` branch holds unreleased breaking changes |
| reqwest | 0.13.5 | 1.85 | feature changes below |
| serde | 1.0.230 | | feature `derive` |
| serde_json | 1.0.157 | | |
| futures | 0.3.34 | | |
| scraper | 0.29.0 | not declared | |
| url | 2.5.9 | | |
| askama | 0.16.1 | 1.88 | |
| askama_web | 0.16.0 | 1.88 | axum integration |
| maud | 0.28.0 | not declared | released 2026-12-13, API rewritten |
| moka | 0.12.16 | 1.71.1 | feature `future` for async |
| tower-http | 0.7.1 | 1.65 | feature `trace` |
| tracing | 0.1.45 | | |
| tracing-subscriber | 0.3.24 | | feature `env-filter` |
| thiserror | 2.0.27 | | |
| wiremock | 0.6.5 | | dev-dependency |

Each is at `https://crates.io/crates/<name>`. Blank means not checked.

### Breaking details

**axum 0.8** ([changelog](https://github.com/tokio-rs/axum/blob/main/axum/CHANGELOG.md))
- Paths are `/{id}` and `/{*rest}`. The old `/:id` and `/*rest` **panic**.
- Use the examples at the release tag, not `main`: on `main`, `axum::serve(...)` no longer returns a `Result`, so its hello-world omits `.unwrap()`. For 0.8.9 use https://github.com/tokio-rs/axum/tree/axum-v0.8.9/examples

```rust
// from examples/hello-world at tag axum-v0.8.9
use axum::{response::Html, routing::get, Router};

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(handler));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}

async fn handler() -> Html<&'static str> {
    Html("<h1>Hello, World!</h1>")
}
```

**reqwest 0.13** ([changelog](https://github.com/seanmonstar/reqwest/blob/master/CHANGELOG.md))
- `rustls` is the default TLS backend, with aws-lc as crypto provider. `rustls-tls` was renamed `rustls`.
- **`.query()` and `.form()` are now opt-in features**, off by default. `.json()` also needs its feature. Older tutorials will not compile without them.

**Templates**
- askama's `render()` returns a `Result<String, _>`; you build the response yourself. For automatic `IntoResponse`, derive `askama_web::WebTemplate` with feature `axum-0.8` ([askama book](https://github.com/askama-rs/askama/blob/main/book/src/frameworks.md)).
- maud: feature `axum`. In 0.28 the `html!` return type is **`Html`**; `Markup` is a deprecated alias ([docs.rs](https://docs.rs/maud/0.28.0/maud/)). Tutorials and the projects in section 3 use `Markup` (0.27). It also shares its name with `axum::response::Html`, so do not import both unaliased.

### Dependency block
Assembled from the feature lists above; **not compiled**.

```toml
[dependencies]
axum = "0.8.9"
tokio = { version = "1.55", features = ["full"] }
reqwest = { version = "0.13.5", features = ["json", "query", "gzip"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
futures = "0.3"
url = "2.5"
askama = "0.16"
askama_web = { version = "0.16", features = ["axum-0.8"] }
moka = { version = "0.12", features = ["future"] }
tower-http = { version = "0.7", features = ["trace"] }
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
thiserror = "2"
# scraper = "0.29"    # only for HTML-parsing engines

[dev-dependencies]
wiremock = "0.6"
```

---

## 6. Official learning resources

| Resource | URL | Note |
|---|---|---|
| The Rust Book | https://doc.rust-lang.org/book/ | Current text assumes Rust 1.99.1+ and edition 2024 |
| Book, async chapter | https://doc.rust-lang.org/book/ch17-00-async-await.html | Read before Tokio |
| Rust by Example | https://doc.rust-lang.org/stable/rust-by-example/ | |
| Rustlings | https://github.com/rust-lang/rustlings | Exercises |
| Tokio tutorial | https://tokio.rs/tokio/tutorial | |
| axum docs / examples | https://docs.rs/axum/0.8.9/axum/ and the tagged examples link above | See `hello-world`, `templates`, `testing`, `error-handling`, `tracing-aka-logging` |
| reqwest docs | https://docs.rs/reqwest/0.13.5/reqwest/ | |
| SearXNG engine docs | https://docs.searxng.org/dev/engines/engine_overview.html | |

### Windows: Rust
The MSVC toolchain needs Visual Studio's C++ build tools and a Windows SDK. `rustup-init` offers to install them automatically (Visual Studio Community, free for individuals, academic and open source use). Source: https://rust-lang.github.io/rustup/installation/windows-msvc.html

### Windows: Docker Desktop
Source: https://docs.docker.com/desktop/setup/install/windows-install/ and https://docs.docker.com/desktop/features/wsl/
- WSL 2.1.5 or later, WSL 2 feature on, 64-bit CPU with SLAT, 8 GB RAM, virtualization enabled in BIOS/UEFI.
- Listed Windows 11 editions: Enterprise, Pro, Education, 23H2 or later. **Home is not in that list**, yet the same page says Home can run Linux containers, which is all SearXNG needs. The page is inconsistent, so check this first on a Home machine.
- Free for personal use and education.

---

## 7. Terminology

- **Browser:** a program that fetches and renders web pages (Chrome, Firefox).
- **Search engine:** a service that crawls the web and answers queries from its own index (Google, Brave Search, Stract).
- **Metasearch engine:** a service with no web index of its own that forwards a query to several engines, then merges and ranks the answers (SearXNG).

The CV item describes a **metasearch engine**; "Browser Integration" means adding it to a browser as a search provider. Building that is a realistic Rust learning project. Building a browser is a different, far larger one.

**If a real browser is the goal:** [Servo](https://github.com/servo/servo) is a web rendering engine in Rust (39,250 stars, MPL-2.0, active). Its README still calls it a prototype, and it is embeddable through the `servo` crate (0.9.0, December 2026). It has a strict "No AI" contribution policy.

**The practical route is a webview:** [wry](https://github.com/tauri-apps/wry) (0.58.2, active) and [Tauri](https://github.com/tauri-apps/tauri) (2.13.1 stable, 3.0.0-alpha.7 in preview) draw a window using the operating system's engine: WebView2 on Windows (preinstalled on Windows 11), WebKit on macOS and Linux ([webview versions](https://v2.tauri.app/reference/webview-versions/)). You write the shell around the engine, not the engine.

---

## Not verified

1. The Compose stack was not started, and no Rust code or dependency block was compiled.
2. `docker compose` with the `:Z` volume flag and file ownership on Windows bind mounts was not tested.
3. Firefox's exact menu steps: Mozilla's help site blocked automated fetching.
4. Docker Desktop support on Windows 11 Home: Docker's page is inconsistent (section 6).
5. Stack Exchange's keyless quota of 300 was seen in a live response; the time window was not confirmed in the docs.
6. Whether Brave requires a card for the free credit.
7. The Rust projects were not run. Their upstream lists come from source and README, so some scrapers may currently be broken.
8. The docs' template-update command passes two URLs to one `-O`. By curl's documented behaviour that saves only the first file, so prefer the setup command with two `-O` flags. Not tested.
