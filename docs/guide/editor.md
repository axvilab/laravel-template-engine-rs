---
title: The screen to edit on
summary: Build a template editor from the variables, filters, checks and previews the package gives as JSON.
order: 8
---

# The screen to edit on

The package has no screen of its own. One call gives what yours needs:

```rust
let schema = editor::schema().await?;
```

```json
{
  "types": [{
    "key": "order.placed",
    "description": "A customer placed an order",
    "recipients": ["customer"],
    "variables": [
      { "name": "customer", "path": "customer", "type": "recipient", "description": "The customer", "optional": false,
        "fields": [{ "name": "email", "path": "customer.email", "type": "text" }, "..."] },
      { "name": "order", "path": "order", "type": "object", "fields": [
        { "name": "items", "path": "order.items", "type": "list",
          "item": { "type": "object", "fields": [{ "name": "name", "path": "item.name", "type": "text" }, "..."] } },
        "..."
      ] }
    ],
    "example": { "customer": { "email": "olena@example.com" }, "order": { "number": "1042" } }
  }],
  "filters": [{ "name": "money", "description": "...", "example": "{{ order.total | money(\"UAH\") }}",
                "args": [{ "name": "currency", "type": "text", "required": false }] }],
  "tests": ["defined", "none"],
  "cheat_sheet": "# Template syntax ..."
}
```

It also has your pictures, fonts, layouts and channels.

## What to make of it

- **A list of variables** beside the text, where a click puts `{{ path }}` in. The fields of a list start with `item`, for use inside
  `{% for item in ... %}`.
- **Hints while typing**, from the same paths and filters.
- **Mistakes beside their fields**, from [`templates::check`](saving.md).
- **A preview**, and a "Send me a test" button.
- **The sheet** [for the people who write](syntax.md), which is in `cheat_sheet`.

Templates are a model, so a list of them is a query:

```rust
let templates = Template::query().filter(Template::type_key.eq("order.placed")).get().await?;
```
