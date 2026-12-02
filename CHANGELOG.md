# Changelog

All notable changes to this package are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the package follows
[Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-12-03

First release.

### Added

- `#[derive(TemplateData)]`: template types with their variable tree, descriptions, recipient
  variables, example data and default templates. Types are found without registration.
- The `template_engine_templates` table and the `Template` model, with text by language and typed
  `MailSettings` and `DocumentSettings`. The migration stops with a clear message when the table
  already exists.
- MiniJinja templates in a sandbox:
  - only the type's data and a whitelist of filters and tests;
  - no includes, imports, macros or calls;
  - HTML escaping;
  - limits on work, output, nesting and time.
- Locale-aware filters with CLDR data: `money`, `number`, `date` with month names, and `plural`.
  Applications add their own with `TemplateEngineServiceProvider::filter`.
- Checks before saving, as structured issues with field, line, column, code and suggestion:
  - syntax;
  - unknown variables, with "did you mean";
  - `for` over non-lists;
  - filters, their arguments and input;
  - plural forms per language;
  - forbidden tags and calls;
  - nesting and length;
  - recipients and addresses;
  - attached documents, paper, languages and types.
- Emails through the queue, rendered in the worker:
  - recipient variables and addresses in `to`, `cc` and `bcc`, one email per `to` address;
  - the recipient's language with fallbacks;
  - inlined CSS and a plain text version;
  - generated documents and files as attachments.
- Documents as HTML or PDF (the `pdf` feature, with printpdf), for download or as
  attachments.
- `templates::preview` with example data, `templates::send_test` to one address,
  `templates::check`, `templates::create` and `templates::update`.
- `editor::schema()` and `editor::CHEAT_SHEET` for building an editor.
- `laravel template-engine:install-defaults`, which never overwrites existing templates.
- Events: `TemplateRendered`, `TemplateMessageSent`, `TemplateMessageFailed`.

## Roadmap

- 0.2:
  - global blocks (company details, signature, footer);
  - layouts and branding per tenant;
  - exporting and importing templates between environments;
  - highlighting the conditions that matched in previews;
  - images and fonts in PDF documents;
  - Typst documents.
- 0.3:
  - SMS, Telegram and push channels through Laravel Rust's notification channels;
  - unsubscribing by message type.
