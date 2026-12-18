<p align="center">
  <img src="https://raw.githubusercontent.com/axvilab/laravel-template-engine-rs/main/assets/logo.png" alt="laravel-template-engine" width="128">
</p>

# laravel-template-engine

[![Crates.io](https://img.shields.io/crates/v/laravel-template-engine.svg)](https://crates.io/crates/laravel-template-engine)
[![Docs.rs](https://docs.rs/laravel-template-engine/badge.svg)](https://docs.rs/laravel-template-engine)
[![CI](https://github.com/axvilab/laravel-template-engine-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/axvilab/laravel-template-engine-rs/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

Emails, documents and notification texts for [Laravel Rust](https://crates.io/crates/laravel-rust) that your team edits without a
deploy. Your code says what happened:

```rust
laravel_template_engine::send(OrderPlaced { customer, order }).await?;
```

What the customer reads, in which language, and who gets a copy is in the database.

## Features

- A template type is a struct with one derive; nothing to register
- Each reader gets the email in their own language
- Invoices and contracts as HTML or PDF, without a browser on the server
- Texts for SMS, Slack, Telegram or any other channel
- Money, dates and plurals in the rules of each language
- Checks before saving that name the mistake, its line and the right word
- Previews, test emails and JSON for an editor of your own
- A sandbox with limits on time, size and work
- Templates moved between environments as a file
- SQLite, PostgreSQL, MySQL and MariaDB

## Installation

```toml
[dependencies]
laravel-template-engine = { version = "0.7", features = ["pdf"] }
```

Register it in `src/app.rs`, then run `laravel migrate`:

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(TemplateEngineServiceProvider::new());
    })
```

[The first template](https://github.com/axvilab/laravel-template-engine-rs/blob/main/docs/start/first-template.md) goes on from here.

## Documentation

- [Start](https://github.com/axvilab/laravel-template-engine-rs/blob/main/docs/index.md)
- [Writing a template](https://github.com/axvilab/laravel-template-engine-rs/blob/main/docs/guide/syntax.md), a sheet for the people who write
- [Who gets an email](https://github.com/axvilab/laravel-template-engine-rs/blob/main/docs/guide/recipients.md)
- [Documents and PDF](https://github.com/axvilab/laravel-template-engine-rs/blob/main/docs/guide/documents.md)
- [Checking, saving and trying](https://github.com/axvilab/laravel-template-engine-rs/blob/main/docs/guide/saving.md)
- [The screen to edit on](https://github.com/axvilab/laravel-template-engine-rs/blob/main/docs/guide/editor.md)
- [Settings](https://github.com/axvilab/laravel-template-engine-rs/blob/main/docs/reference/settings.md)
- [Every page](https://github.com/axvilab/laravel-template-engine-rs/tree/main/docs)

## Testing

```shell
cargo test --features sqlite,pdf
```

runs on SQLite, in memory. For PostgreSQL and MySQL:

```shell
docker compose up -d
TEMPLATE_ENGINE_TEST_POSTGRES_URL=postgres://postgres:secret@127.0.0.1:55432/postgres \
TEMPLATE_ENGINE_TEST_MYSQL_URL=mysql://root:secret@127.0.0.1:53306/templates \
    cargo test --features postgres,mysql,pdf
```

## Support

If laravel-template-engine saves you time, you can support its development by getting one of my books. They're about Rust and Laravel Rust, written for Laravel developers: [axvi.dev/books](https://axvi.dev/books).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without
any additional terms or conditions.
