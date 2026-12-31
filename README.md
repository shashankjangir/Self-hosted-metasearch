# Self-hosted metasearch

A private search engine that runs on my own PC. It sends each query to other search engines and merges what comes back.

The project has two parts. The first is [SearXNG](https://github.com/searxng/searxng), running in Docker and set as a search engine in Chrome. The second is a smaller metasearch engine in Rust, which I'm building to learn how one works.

## Status

As of 2026-12-31:

- SearXNG runs on Windows 11 through Ubuntu (WSL) and Docker Compose. Only this PC can reach it.
- The Rust engine is a draft written with Claude, which I'm studying file by file. It compiles, passes its 8 tests and returns live results, but there is no `Cargo.toml` here yet.

[PLAN.md](PLAN.md) lists what is done and what comes next.

## Run SearXNG

You need Docker with Compose. In a Linux terminal:

```bash
mkdir -p ~/searxng/core-config && cd ~/searxng
curl -fsSL \
  -O https://raw.githubusercontent.com/searxng/searxng/master/container/docker-compose.yml \
  -O https://raw.githubusercontent.com/searxng/searxng/master/container/.env.example
cp -i .env.example .env
echo 'SEARXNG_HOST=127.0.0.1' >> .env
docker compose up -d
```

Then open <http://localhost:8080>. To search from Chrome's address bar, add `http://localhost:8080/search?q=%s` as a site search and make it the default.

The [guide](docs/GUIDE.md) also covers setting up WSL, Docker and Rust.

## How the Rust engine works

```
browser -> main.rs -> search.rs -> engines.rs -> rank.rs -> page.rs
```

It asks Wikipedia, Hacker News and crates.io at the same time through their public APIs. Results that point to the same page are merged, and a page scores higher when more than one source returns it. If a source fails, the others still show.

## Files

| Path | Contents |
|---|---|
| [PLAN.md](PLAN.md) | Steps and decisions |
| [docs/GUIDE.md](docs/GUIDE.md) | Setup commands and the Rust code, explained |
| [docs/research.md](docs/research.md) | Facts and sources behind the guide |
| `src/` | Draft Rust code |
