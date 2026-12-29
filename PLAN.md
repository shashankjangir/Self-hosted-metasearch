# Project plan

A self-hosted metasearch engine: run SearXNG first, then build a small one in Rust.

Status on 2026-12-29: planning finished, nothing installed yet.

## Decisions

| Topic | Decision |
|---|---|
| Where it runs | One Windows 11 PC, everything on C: inside Ubuntu (WSL) |
| D: drive | Not used. It is exFAT, which WSL most likely can't use. It is not reformatted |
| Scope | Full project: SearXNG, the Rust engine, and packaging it with Docker |
| Space | About 10 GB estimated, 20 GB set aside |
| Rust code | Written by Claude, one file at a time, and studied by the owner, who is new to coding |
| Deadline | None |
| Publishing | Public GitHub repository, once the owner approves it |

## Steps

- [ ] **1. Repair WSL.** Reinstall it, restart, add Ubuntu. Done when Ubuntu opens.
- [ ] **2. Install the tools.** Docker and Rust inside Ubuntu. Done when `docker run hello-world` works.
- [ ] **3. Run SearXNG.** Docker Compose, then add it to the browser. Done when the address bar searches with it.
- [ ] **4. Learn the basics.** Variables, functions, structs, errors, what an API is.
- [ ] **5. Build the Rust engine.** Five files, each explained and tested before the next.
- [ ] **6. Improve it.** GitHub and Stack Exchange sources, caching, pausing engines that fail.
- [ ] **7. Package it** with Docker Compose.
- [ ] **8. Publish.** README, screenshot, public repository.

For each file in step 5: explain it back in your own words, make one small change yourself, and answer a few interview questions.

If the WSL repair fails: try Microsoft's MSI installer, then fall back to an online Linux machine such as GitHub Codespaces.

## What is in this folder

| Path | Contents |
|---|---|
| `PLAN.md` | This plan |
| `docs/GUIDE.md` | Step-by-step guide with commands and explanations |
| `docs/research.md` | Facts and sources behind the guide |
| `src/` | Draft Rust code, the same as in the guide |

The code is a draft. `engines.rs`, `rank.rs`, `search.rs` and `page.rs` were compiled and tested online. `main.rs` was not. There is no `Cargo.toml` yet, so it can't be built until step 5.
