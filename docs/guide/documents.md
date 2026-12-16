---
title: Documents and PDF
summary: Make invoices and contracts as PDF or HTML from templates, for a download or an attachment.
order: 4
---

# Documents and PDF

```rust
pub async fn invoice(Params(id): Params<i64>) -> laravel::Result<laravel::http::Download> {
    let order = load_order(id).await?;
    let invoice = laravel_template_engine::document(&order).named("Invoice").locale("uk").render().await?;
    Ok(invoice.into_download())
}
```

A type with one active document template doesn't need `.named(..)`.

To attach a document to an email, the email's template names it, as
[the first template](../start/first-template.md) does with `.attach_document("Invoice")`.

## Its settings

| Setting | Values |
|---|---|
| `format` | `pdf` (with the `pdf` feature) or `html` |
| `paper` | `a4` (default), `a3`, `a5`, `a6`, `letter`, `legal`, … |
| `orientation` | `portrait` or `landscape` |
| `filename` | A template itself, such as `invoice-{{ order.number }}`; the extension is added |
| `layout` | A [layout](layouts.md) the text goes into |
| `margins` | `{"top": 15, "right": 15, "bottom": 15, "left": 15}`, in millimeters, for PDFs |
| `font_family`, `font_size`, `line_height` | The text's font, its size in points and the line spacing, such as `"Times New Roman"`, `12`, `1.15` |

CSS in the template wins over these.

## What to expect of a PDF

It is made in Rust by [printpdf](https://crates.io/crates/printpdf), so there is no browser to install. Keep the HTML simple and lay it out with
tables. Text in any script works, as the font goes into the file.
