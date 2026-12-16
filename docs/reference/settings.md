---
title: Settings
summary: Every setting of Laravel Template Engine and its default.
order: 1
---

# Settings

In `.env`:

| Variable | Default | What it does |
|---|---|---|
| `TEMPLATE_ENGINE_LOCALE` | `en` | The language used when a recipient's language has no text |
| `TEMPLATE_ENGINE_CURRENCY` | `USD` | The currency of `money` without an argument |
| `TEMPLATE_ENGINE_QUEUE_CONNECTION` | the default | The queue connection emails go through |
| `TEMPLATE_ENGINE_QUEUE` | the default | The queue emails go on |
| `TEMPLATE_ENGINE_TEST_PREFIX` | `[Test] ` | What a test send puts before the subject |

The limits of a render have settings too:

| Variable | Default | What it limits |
|---|---|---|
| `TEMPLATE_ENGINE_FUEL` | `2000000` | work: roughly steps and turns of loops |
| `TEMPLATE_ENGINE_MAX_OUTPUT` | 2 MiB | the size of what comes out |
| `TEMPLATE_ENGINE_TIMEOUT_MS` | `2000` | the time |
| `TEMPLATE_ENGINE_MAX_DEPTH` | `10` | `if` and `for` inside each other |
| `TEMPLATE_ENGINE_MAX_LENGTH` | `200000` | the length of a template's text |

In code they are in `TemplateEngineConfig`, which `config.section_mut::<TemplateEngineConfig>()` changes.

## Features of the crate

| Feature | What it adds |
|---|---|
| `pdf` | [documents as PDF](../guide/documents.md) |
| `sqlite`, `postgres`, `mysql` | that driver, if nothing else in your application names one |
