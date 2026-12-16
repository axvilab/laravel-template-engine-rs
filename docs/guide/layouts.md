---
title: Layouts
summary: Keep the header, footer and styles of all emails in one place.
order: 9
---

# Layouts

A layout is what all your emails share: the logo, the company's details, the styles. You write it in code, and a template chooses it, so people write only the
text.

```rust
TemplateEngineServiceProvider::new()
    .layout("brand", BRAND)
```

`BRAND` is the file, `include_str!("../resources/layouts/brand.html")`:

```html
<style>
  .header { border-bottom: 2px solid #0a6; padding-bottom: 8px }
  .footer { color: #777; font-size: 12px }
</style>
<div class="header"><img src="logo" alt="Acme" style="width: 40mm"></div>
{{ content }}
<div class="footer">
  {% if locale == "uk" %}ТОВ «Акме», Київ{% else %}Acme Ltd., Kyiv{% endif %}
</div>
```

| Variable | What it is |
|---|---|
| `content` | the template's own text |
| `subject` | the email's subject |
| `locale` | the language |

The template's settings name it: `"layout": "brand"`. Documents take layouts too.

The styles are written into the tags of an email, as mail programs need. A layout with a mistake, or without `{{ content }}`, stops the application when it
starts.
