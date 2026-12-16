---
title: Installation
summary: Add templates that your team edits to a Laravel Rust application.
order: 1
---

# Installation

You need Laravel Rust 0.4 and Rust 1.99 or later.

```toml
[dependencies]
laravel-template-engine = { version = "0.7", features = ["pdf"] }
```

Leave `pdf` out if you need only emails and HTML.

Register it in `src/app.rs`:

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(TemplateEngineServiceProvider::new());
    })
```

Create its table:

```shell
laravel migrate
```

Emails go out through the queue, so a worker must run:

```shell
laravel queue:work
```

Next: [the first template](first-template.md).
