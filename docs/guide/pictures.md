---
title: Pictures and fonts
summary: Show a logo or a signature in emails and PDFs, and use your own fonts.
order: 6
---

# Pictures and fonts

Give them names on the provider:

```rust
TemplateEngineServiceProvider::new()
    .image("logo", LOGO.to_vec())
    .font("Inter", INTER.to_vec())
```

`LOGO` and `INTER` are the files, compiled into the application: `include_bytes!("../resources/images/logo.png")`.

A template shows a picture by its name:

```html
<img src="logo" alt="Acme" style="width: 40mm">
```

| Where | How the picture gets there |
|---|---|
| Emails | Attached to the email and shown inline (`cid:logo`), because Gmail and Outlook don't show `data:` pictures |
| PDF documents | Drawn into the PDF |
| HTML documents and previews | As a `data:` URI, so a browser shows it |

PNG, JPEG and GIF work.

An `https://` picture works in emails and HTML, where the reader's program loads it. A PDF takes nothing from the internet, so there it is refused when the
template is saved.

Fonts are for PDFs: write `font-family: Inter`. Without one a system font is used.
