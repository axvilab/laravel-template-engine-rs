---
title: Writing a template
summary: A sheet for the people who write templates, with values, conditions, lists, money, dates and plurals.
order: 3
---

# Writing a template

This page is for the people who write the texts. You don't have to be a programmer.

| You want to | Write |
|---|---|
| Insert a value | `{{ customer.name }}` |
| Show something only sometimes | `{% if order.delivery == "courier" %} … {% else %} … {% endif %}` |
| Check that a value is there | `{% if customer.phone %} … {% endif %}` |
| Repeat for each item of a list | `{% for item in order.items %} {{ item.name }} {% endfor %}` |
| Number the items | `{{ loop.index }}`, and `loop.first`, `loop.last` |
| Show text when a list is empty | `{% for item in order.items %} … {% else %} No items {% endfor %}` |
| A fallback for a missing value | `{{ customer.phone \| default("—") }}` |
| An amount with its currency | `{{ order.total \| money("UAH") }}` → 1 250,50 ₴ |
| A number | `{{ order.weight \| number(2) }}` → 1 250,50 |
| A date | `{{ order.placed_at \| date("%d.%m.%Y") }}` → 03.12.2026 |
| A date with the month's name | `{{ order.placed_at \| date("%d %B %Y") }}` → 03 грудня 2026 |
| The right word for a number | `{{ count }} {{ count \| plural("товар", "товари", "товарів") }}` |
| Change case | `{{ name \| upper }}`, `{{ name \| lower }}`, `{{ name \| title }}` |
| Count a list's items | `{{ order.items \| length }}` |
| A picture the developers added | `<img src="logo" alt="Acme">` |
| A note only for you | `{# this text is not sent #}` |

## Money, numbers and dates

They follow the language of the text: `money("UAH")` gives `1 250,50 ₴` in Ukrainian and `UAH 1,250.50` in English.

## The right word for a number

Give `plural` as many words as the language has forms. English has two, `"item", "items"`. Ukrainian and Polish have three:
`"товар", "товари", "товарів"`. When the number of words is wrong, the check says how many are needed.

## Everything else

Other filters: `trim`, `replace`, `capitalize`, `round`, `abs`, `int`, `float`, `string`, `first`, `last`, `join`, `sort`, `reverse`,
`sum`, `min`, `max`, `unique`.

After `is`: `defined`, `none`, `odd`, `even`, `divisibleby`, `number`, `string`, `startingwith`, `endingwith`.

The syntax is that of [MiniJinja](https://docs.rs/minijinja), which is Jinja's.
