---
title: Limits and safety
summary: What a template can and can't reach, and the limits that keep it from overloading the server.
order: 2
---

# Limits and safety

People who aren't programmers write templates, so a template can do little harm.

It sees its type's data, the [filters](../guide/syntax.md) and `range`, and nothing else: no functions, no files, no network, no other templates.
`include`, `import`, `extends` and `macro` are refused.

Values are escaped, so a name such as `<script>` stays text.

Every render has limits:

| Limit | Default | Setting |
|---|---|---|
| Work, roughly steps and loop iterations | 2,000,000 | `TEMPLATE_ENGINE_FUEL` |
| Output | 2 MiB | `TEMPLATE_ENGINE_MAX_OUTPUT` |
| Time | 2 s | `TEMPLATE_ENGINE_TIMEOUT_MS` |
| Nesting of `if` and `for` | 10 | `TEMPLATE_ENGINE_MAX_DEPTH` |
| Length of a template's text | 200,000 characters | `TEMPLATE_ENGINE_MAX_LENGTH` |

A render that goes past one stops, and the error says which.
