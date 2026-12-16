---
title: SMS, Slack, Telegram
summary: Let people write the texts of notifications while Laravel delivers them over any channel.
order: 5
---

# SMS, Slack, Telegram

The package writes the text, and your Laravel notification delivers it. Phone numbers, retries and the queue stay with Laravel.

A notification template is plain text for one channel, in each language. `sms` and `slack` are there. Name the others you use, so that people can
choose them:

```rust
TemplateEngineServiceProvider::new().channel("telegram", "Telegram")
```

## In a notification

Load the texts first, then give each channel its own:

```rust
pub struct OrderShippedNotice {
    pub texts: NotificationTexts,
}

#[notification]
impl OrderShippedNotice {
    fn sms(&self, user: &User) -> laravel::Result<String> {
        self.texts.text("sms", user.locale.as_deref())
    }
}
```

```rust
let texts = laravel_template_engine::notification(&OrderPlaced { customer, order }).await?;
notification::to(&user).queue(OrderShippedNotice { texts }).await?;
```

A channel from another package, such as Telegram, is one more method, with that package's `#[via(..)]`.

## When nobody wrote a text

`text(..)` is an error then, and the notification isn't sent. To send only where there is a text, use `render(..)`, which gives `None`, or ask
`texts.channels()` which channels have one.

A type has one active template for each channel.
