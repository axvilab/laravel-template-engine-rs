---
title: From staging to production
summary: Move templates between environments as a file, without losing what people changed.
order: 10
---

# From staging to production

```shell
laravel template-engine:export --path templates.json
laravel template-engine:import templates.json --dry-run
laravel template-engine:import templates.json
```

`--type order.placed` exports one type. `--dry-run` only says what would change.

- A template with the same type and name counts as the same one. It is **left as it is**, so nobody's work in production is lost. `--overwrite` replaces it.
- Each template is checked as if somebody saved it. One with a mistake is left out, with the reason, and the command exits with `1`.
- Attached documents are found by name.

From code, `transfer::export` and `transfer::import` do the same.
