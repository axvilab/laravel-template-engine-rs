---
title: Who gets an email
summary: Let a template name its recipients and copies, and write to each in their own language.
order: 2
---

# Who gets an email

A `Recipient` in the type is somebody a template can write to:

```rust
let customer = Recipient::new("olena@example.com").name("Olena").locale("uk");
```

It may be an `Option`, skipped when there is none, or a `Vec`, for everyone in it.

A template then names recipients of its type and plain addresses, in `to`, `cc` and `bcc`:

```json
{ "to": ["customer"], "cc": ["Accounting <accounting@example.com>"], "bcc": [] }
```

**Everyone in `to` gets an email of their own**, so customers never see each other's addresses. `cc` and `bcc` get a copy of each.

## The language

The email is in the recipient's language. If the template has no text in `uk-UA`, it looks for `uk`, then for the language in
`TEMPLATE_ENGINE_LOCALE`, then takes the first it has. A plain address has no language, so it gets the default one.

## Several templates

Every active template of the type is sent. Turn one off and it isn't.

To send one that somebody picked, such as a newsletter, name it. It may be turned off, so it never goes out by itself:

```rust
laravel_template_engine::mail(issue).template(template_id).send().await?;
```

## Files and headers

```rust
laravel_template_engine::mail(order)
    .attach(MailAttachment::storage("terms/2026.pdf"))
    .header("List-Unsubscribe", format!("<{unsubscribe_url}>"))
    .send()
    .await?;
```
