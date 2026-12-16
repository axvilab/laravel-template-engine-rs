---
title: Template types
summary: Describe the data of a template type with one derive in Laravel Rust.
order: 1
---

# Template types

A template type is a struct with a key. Its fields are the variables of its templates:

```rust
#[derive(Serialize, TemplateData)]
#[template(key = "report.daily", example = DailyReport::example)]
pub struct DailyReport {
    #[template(description = "What the report is about")]
    pub title: String,
    pub count: i64,
}
```

| Attribute | What it is |
|---|---|
| `key` | the type's name in the database; don't change it later |
| `example` | a function that gives made-up data for previews; needed with `key` |
| `description` | what the type is for |
| `defaults` | a function with [the templates it begins with](../start/first-template.md) |

## What a field can be

- text, numbers, `bool`
- dates: `Timestamp`, `ZonedDateTime`, `civil::Date`, `civil::DateTime`, or chrono's
- `Option` and `Vec` of any of these
- another struct with `#[derive(Serialize, TemplateData)]`, without a key
- [`Recipient`](recipients.md), somebody to write to
- `serde_json::Value`, which the checks don't look into

`#[serde(rename)]` and `#[serde(skip)]` count, so a template sees the names your JSON would have.

## Find them

`laravel_template_engine::types()` lists the types, and `find_type("order.placed")` gives one.
