# rumenx-chatbot

[![CI](https://github.com/RumenDamyanov/rust-chatbot/actions/workflows/ci.yml/badge.svg)](https://github.com/RumenDamyanov/rust-chatbot/actions/workflows/ci.yml)
[![CodeQL](https://github.com/RumenDamyanov/rust-chatbot/actions/workflows/github-code-scanning/codeql/badge.svg)](https://github.com/RumenDamyanov/rust-chatbot/actions/workflows/github-code-scanning/codeql)
[![Dependabot](https://github.com/RumenDamyanov/rust-chatbot/actions/workflows/dependabot/dependabot-updates/badge.svg)](https://github.com/RumenDamyanov/rust-chatbot/actions/workflows/dependabot/dependabot-updates)
[![codecov](https://codecov.io/gh/RumenDamyanov/rust-chatbot/branch/master/graph/badge.svg)](https://codecov.io/gh/RumenDamyanov/rust-chatbot)
[![crates.io](https://img.shields.io/crates/v/rumenx-chatbot.svg)](https://crates.io/crates/rumenx-chatbot)
[![docs.rs](https://docs.rs/rumenx-chatbot/badge.svg)](https://docs.rs/rumenx-chatbot)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE.md)

`rumenx-chatbot` keeps a conversation, checks the next user message, and asks a model for the reply. The model is a trait. This crate includes an echo model and a scripted model so tests and local tools do not need a network. It can also build an OpenAI-compatible JSON body. It does not send that body.

This is a beta. Provider HTTP clients, streaming, and stored transcripts wait for a later beta. The crate targets Rust 1.85. Guides live in the [project wiki](https://github.com/RumenDamyanov/rust-chatbot/wiki).

## Chatbot family

These packages talk to AI providers. Their call shapes differ, and this README says where.

- [php-chatbot](https://github.com/RumenDamyanov/php-chatbot) — PHP 8.3+, with provider clients
- [npm-chatbot](https://github.com/RumenDamyanov/npm-chatbot) — TypeScript, with provider clients
- [go-chatbot](https://github.com/RumenDamyanov/go-chatbot) — Go module, with provider clients and framework adapters
- [rust-chatbot](https://github.com/RumenDamyanov/rust-chatbot) — this crate

## Rust crates

These crates are separate. Each one has its own API.

- [rust-sitemap](https://github.com/RumenDamyanov/rust-sitemap) — XML, text, HTML, and Google News sitemaps
- [rust-feed](https://github.com/RumenDamyanov/rust-feed) — RSS 2.0, Atom 1.0, and JSON Feed 1.1
- [rust-calendar](https://github.com/RumenDamyanov/rust-calendar) — iCalendar events
- [rust-vcard](https://github.com/RumenDamyanov/rust-vcard) — vCard 3.0 and 4.0
- [rust-seo](https://github.com/RumenDamyanov/rust-seo) — meta tags, JSON-LD, and a deterministic score
- [rust-geolocation](https://github.com/RumenDamyanov/rust-geolocation) — Cloudflare country headers and language choice

## Differences from the other chatbot packages

- `0.1.0-beta.1` is a prerelease. `cargo add rumenx-chatbot` will not select it. Pin the beta version below.
- There is no provider client in this beta. Implement `Model`, or send the JSON from `openai_chat_body` yourself.
- There is no streaming, embeddings, database, or framework adapter.
- The allowance is a count per client until you reset the window. The other packages use a time window.
- The application chooses the client id. This crate does not read `X-Forwarded-For`.

## Install

```toml
[dependencies]
rumenx-chatbot = "0.1.0-beta.1"
```

## A scripted reply

```rust
use rumenx_chatbot::{Conversation, Limits, ScriptedModel};

let mut conversation = Conversation::new(Some("Be brief."), Limits::default(), 8).unwrap();
let model = ScriptedModel::new(vec![("Hello".into(), "Hi.".into())]).unwrap();
let reply = conversation.ask(&model, "Hello").unwrap();
```

`reply` is `Hi.`. The conversation stores the system text, the user message, and the assistant reply. A later `ask` sends that history to the model.

## Development

```bash
make quality
make coverage
```

`make quality` checks formatting, runs Clippy with warnings denied, and runs the tests. Coverage uses `cargo-tarpaulin`. `make audit` uses `cargo-audit`.

Publishing happens from a GitHub Release. The tag is `v0.1.0-beta.1` or `0.1.0-beta.1`, and the version after an optional `v` must match `Cargo.toml`. A bare tag push does not publish the crate. If the release was saved as a pre-release and the workflow did not start, open Actions, choose **Publish to crates.io**, run it from branch `master`, and enter that tag.

## License

MIT. See [LICENSE.md](LICENSE.md).
