---
title: Events and history
summary: Write a log of sent emails or a history of template changes with the events of Laravel Template Engine.
order: 3
---

# Events and history

| Event | When |
|---|---|
| `TemplateRendered` | A template rendered: for an email, a document, a preview or a test send |
| `TemplateMessageSent` | An email went to the mailer |
| `TemplateMessageFailed` | An email couldn't be rendered or sent |

Each has `template_id`, `type_key`, `kind`, `locale` and `recipient`, and the one about a failure has `error` too.

The package keeps no log of what was sent. Write one if you need it:

```rust
#[listener]
async fn log_failed(event: Event<TemplateMessageFailed>) -> laravel::Result<()> {
    eprintln!("{} didn't reach {}: {}", event.type_key, event.recipient, event.error);
    Ok(())
}
```

When the mailer fails, the queue tries again, three times in all, and the event comes each time. A template that can't be rendered isn't tried
again.

## Who changed what

`Template` is an ordinary model, so a change sends the model's own events. A package that keeps an audit log hears them, and so can you:

```rust
#[listener]
async fn audit(event: Event<Updated<Template>>) -> laravel::Result<()> {
    for change in &event.changes {
        println!("{}: {:?} -> {:?}", change.column, change.old, change.new);
    }
    Ok(())
}
```
