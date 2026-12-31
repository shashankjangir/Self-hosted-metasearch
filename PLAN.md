# Project plan

A self-hosted metasearch engine: run SearXNG first, then build a small one in Rust.

Status on 2026-12-31: steps 1 to 3 are done. SearXNG runs on the PC and works from Chrome's address bar. Step 4 is next.

## Decisions

| Topic | Decision |
|---|---|
| Where it runs | One Windows 11 PC, everything on C: inside Ubuntu (WSL) |
| D: drive | Not used. It is exFAT, which WSL most likely can't use. It is not reformatted |
| Scope | Full project: SearXNG, the Rust engine, and packaging it with Docker |
| Space | About 10 GB estimated, 20 GB set aside |
| Rust code | Written by Claude, one file at a time, and studied by the owner, who is new to coding |
| Deadline | None |
| Publishing | Public GitHub repository |

## Steps

- [x] **1. Repair WSL.** WSL 3.0.5 and Ubuntu 26.04.1 are installed. `winget` timed out, so Microsoft's MSI installer was used.
- [x] **2. Install the tools.** Docker 29.10.2, Compose 5.8.1 and Rust 1.101.0 are installed inside Ubuntu.
- [x] **3. Run SearXNG.** It runs with Docker Compose, only on this PC, with JSON output on. Chrome's address bar searches with it.
- [ ] **4. Learn the basics.** Variables, functions, structs, errors, what an API is.
- [ ] **5. Build the Rust engine.** Five files, each explained and tested before the next.
- [ ] **6. Improve it.** GitHub and Stack Exchange sources, caching, pausing engines that fail.
- [ ] **7. Package it** with Docker Compose.
- [ ] **8. Publish.** The repository is public and has a README. A screenshot is still to add.

Undecided: a simple desktop browser that uses this search engine, built on an existing web engine. If it goes ahead, the suggested place is after the Rust engine.

For each file in step 5: explain it back in your own words, make one small change yourself, and answer a few interview questions.

## What is in this folder

| Path | Contents |
|---|---|
| `README.md` | Short introduction to the project |
| `PLAN.md` | This plan |
| `docs/GUIDE.md` | Step-by-step guide with commands and explanations |
| `docs/research.md` | Facts and sources behind the guide |
| `src/` | Draft Rust code, the same as in the guide |

The code is a draft. All five files compile on Rust 1.101.0 and the 8 tests pass, checked in a temporary project on 2026-12-31. This folder has no `Cargo.toml` yet; step 5 adds it.
