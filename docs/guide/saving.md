---
title: Checking, saving and trying
summary: Save templates with checks that name the mistake, preview them and send yourself a test.
order: 7
---

# Checking, saving and trying

## Save

`templates::create` and `templates::update` check a template first. One with a mistake isn't saved:

```rust
let mut input = TemplateInput::mail("order.placed", "Confirmation")
    .content("en", "Order {{ order.numbr }}", "<p>Thank you!</p>");
input.settings = Settings::Mail(MailSettings {
    to: vec!["customer".into()],
    ..MailSettings::default()
});

if let Err(error) = templates::create(input).await
    && let Some(error) = error.downcast_ref::<TemplateError>()
{
    for issue in error.issues() {
        println!("{issue}");
    }
}
```

```text
content.en.subject (line 1): There's no `order.numbr`. Did you mean `order.number`?
```

Its recipients, copies, layout and attachments are in [its settings](recipients.md).

## Check while typing

`templates::check(&input)` gives the same list and saves nothing. As JSON an issue is:

```json
{
  "field": "content.en.subject",
  "line": 1,
  "column": 10,
  "code": "unknown_variable",
  "message": "There's no `order.numbr`. Did you mean `order.number`?",
  "suggestion": "order.number"
}
```

## Preview

A template that isn't saved yet, filled with the type's example:

```rust
match templates::preview(&input, Some("en")).await? {
    Preview::Mail(mail) => println!("{}", mail.html),
    Preview::Document(document) => println!("{}", document.html),
    _ => {}
}
```

## A test email

```rust
templates::send_test(template.id, "me@example.com", Some("uk")).await?;
```

It goes to this address only, with `[Test]` before the subject.

## What the codes mean

| Codes | What they cover |
|---|---|
| `syntax` | The template doesn't parse |
| `unknown_variable`, `not_a_list` | Variables that don't exist, and `for` over something that isn't a list |
| `unknown_filter`, `filter_arguments`, `filter_input`, `plural_forms` | Filters and how they're used |
| `unknown_test`, `forbidden_call`, `forbidden_tag` | What templates may and may not do |
| `too_deep`, `too_long` | Nesting and length limits |
| `required` | Missing names, text or recipients |
| `unknown_recipient`, `invalid_address` | Recipients |
| `unknown_document`, `invalid_paper`, `pdf_disabled`, `out_of_range`, `invalid_font` | Documents |
| `unknown_image`, `remote_image`, `unknown_layout` | Pictures and layouts |
| `unknown_channel`, `duplicate_channel` | Notifications |
| `unknown_locale`, `unknown_type` | Languages and template types |
