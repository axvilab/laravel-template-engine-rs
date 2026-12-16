---
title: Laravel Template Engine
summary: Emails, documents and notification texts for Laravel Rust that your team edits without a deploy.
order: 1
---

# Laravel Template Engine

Your code says that an order was placed. What the customer reads, in which language, and who gets a copy is in the database, where the
people who run the shop change it themselves.

```rust
laravel_template_engine::send(OrderPlaced { customer, order }).await?;
```

That line sends every template written for `OrderPlaced`: perhaps one email to the customer with an invoice attached, and another to
accounting.

## What it does

- [Emails](guide/recipients.md), each in its reader's language, with copies.
- [Documents](guide/documents.md) such as invoices, as HTML or PDF, without a browser on the server.
- [Texts for SMS, Slack, Telegram](guide/notifications.md) or any other channel.
- [Checks before saving](guide/saving.md): a misspelt variable is named, with the line and the right word.
- [Money, dates and plurals](guide/syntax.md) in the rules of each language.
- A [sandbox](reference/limits.md): a template sees only its own data, and can't hang or overload the server.

## What it leaves to you

There is no screen to edit templates on. The package gives [everything such a screen needs](guide/editor.md), and you draw it with what your
application uses.

Next: [install it](start/installation.md) and [send the first email](start/first-template.md).
