# Changelog

All notable changes to this package are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the package follows
[Semantic Versioning](https://semver.org/).

## [0.9.0] - 2026-12-27

### Changed

- Laravel Rust 0.7 is required.

## [0.8.0] - 2026-12-22

### Changed

- Laravel Rust 0.5 is required.

## [0.7.1] - 2026-12-17

### Changed

- The documentation is in pages, in `docs/`, and the README is a short start. A test checks the code
  they show.

### Fixed

- The example of `templates::preview` compiles.

## [0.7.0] - 2026-12-16

### Changed

- Requires Laravel Rust 0.4. Applications on 0.3 stay on laravel-template-engine 0.6.

## [0.6.0] - 2026-12-09

### Changed

- Requires Laravel Rust 0.3. Applications on 0.2 stay on laravel-template-engine 0.5.

## [0.5.1] - 2026-12-07

### Changed

- README: trimmed to what the package does today. No code changes.

## [0.5.0] - 2026-12-04

### Changed

- Requires `laravel-rust` 0.2. Applications on 0.1 stay on laravel-template-engine 0.4.

## [0.4.0] - 2026-12-04

### Added

- `PendingTemplateMail::header` adds a header to every email of a send, such as
  `List-Unsubscribe` and `List-Unsubscribe-Post` for one-click unsubscribe.
- `PendingTemplateMail::template` sends only the template with the given id, active or not,
  instead of every active email template of the type.

### Changed

- `SendTemplateMail` has a new public field, `headers`. Code that builds the job with a struct
  literal adds `headers: Vec::new()`. Jobs queued by 0.3 still run: the field defaults to empty.

## [0.3.0] - 2026-12-03

### Added

- Notification templates (`Kind::Notification`): the text of a notification for one channel,
  such as `sms`, `slack` or `telegram`, in every language. Laravel's notifications deliver them
  over any channel the application has:
  - `laravel_template_engine::notification(&data)` loads a type's texts;
  - `NotificationTexts::text` and `render` give a channel's text in the recipient's language,
    inside a notification's channel methods.
  - `TemplateEngineServiceProvider::channel` adds the application's channels to `sms` and
    `slack`.
  - The checks are `unknown_channel` (with the closest name) and `duplicate_channel` (one active
    template per type and channel). Previews return `Preview::Notification`, and
    `editor::schema()` lists the channels.

- `laravel template-engine:export` and `template-engine:import`, and `transfer::export` and
  `transfer::import`:
  - templates move between environments as JSON, matched by type and name;
  - existing templates are kept unless `--overwrite` is given, and `--dry-run` reports without
    changing anything;
  - attached documents travel by name;
  - every template is checked, and the ones that don't fit are left out with the reasons.

### Changed

- `Kind`, `Settings` and `Preview` are `#[non_exhaustive]` and have a notification variant.

## [0.2.0] - 2026-12-03

### Added

- Pictures: `TemplateEngineServiceProvider::image(name, bytes)` registers a PNG, JPEG or GIF
  that templates show with `<img src="name">`:
  - attached inline (`cid:`) in emails;
  - drawn in PDFs;
  - as `data:` URIs in HTML documents and previews.
- `data:image/...` pictures in templates, in PDFs too. PDFs load nothing else, even when a `src`
  comes from the data.
- `TemplateEngineServiceProvider::font(family, bytes)` for PDF documents.
- Checks `unknown_image` (with the closest name) and `remote_image` (an `https://` picture in a
  PDF).
- `images` and `fonts` in `editor::schema()`, and a picture row in the cheat sheet.
- Layouts: `TemplateEngineServiceProvider::layout(name, source)` adds shared HTML (a header,
  a footer, styles) with `{{ content }}` where a template's text goes. Templates choose one with
  `layout` in their settings. Layouts see `content`, `subject` and `locale`. The check
  `unknown_layout` suggests the closest name, and `editor::schema()` lists the layouts.
- Document settings `margins`, `font_family`, `font_size` and `line_height`, with the checks
  `out_of_range` and `invalid_font`. `DefaultTemplate::layout`, `margins`, `font` and
  `line_height`.

### Changed

- PDFs are rendered with printpdf directly.
- `MailSettings` has `layout`, and `DocumentSettings` has `layout`, `margins`, `font_family`,
  `font_size` and `line_height`. Stored templates without them read as before.
- `DocumentSettings`, `Settings` and `TemplateInput` are no longer `Eq` (they hold `f32`s), and
  `DocumentFormat` is `#[non_exhaustive]`, so formats such as DOCX can come without a breaking
  release.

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
