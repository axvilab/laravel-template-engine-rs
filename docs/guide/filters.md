---
title: Filters of your own
summary: Add a filter to the templates, with its arguments checked like the built-in ones.
order: 11
---

# Filters of your own

```rust
TemplateEngineServiceProvider::new().filter(
    Filter::new(
        "phone",
        "A phone number with spaces",
        |value: Value, _args: &[Value]| Ok(Value::from(format_phone(&value.to_string()))),
    )
    .example("{{ customer.phone | phone }}"),
)
```

People write `{{ customer.phone | phone }}`. The description and the example are shown in [the editor](editor.md).

`.arg("name", ArgKind::Text, true)` names an argument and says whether it is needed, so the check finds a missing one.
