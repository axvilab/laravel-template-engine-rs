---
title: The first template
summary: Describe an event's data once, then send an email and an invoice that people can edit.
order: 2
---

# The first template

An email about an order, with an invoice attached.

## 1. The data

Describe what a template may show. The struct is found by itself, so there is nothing to register:

```rust
#[derive(Serialize, TemplateData)]
#[template(
    key = "order.placed",
    description = "A customer placed an order",
    example = OrderPlaced::example,
    defaults = OrderPlaced::defaults,
)]
pub struct OrderPlaced {
    #[template(description = "The customer")]
    pub customer: Recipient,
    #[template(description = "The order")]
    pub order: Order,
}

#[derive(Serialize, TemplateData)]
pub struct Order {
    #[template(description = "Order number")]
    pub number: String,
    #[template(description = "Total")]
    pub total: f64,
    #[template(description = "When it was placed")]
    pub placed_at: laravel::time::Timestamp,
    #[template(description = "What was ordered")]
    pub items: Vec<Item>,
}

#[derive(Serialize, TemplateData)]
pub struct Item {
    #[template(description = "Product")]
    pub name: String,
    #[template(description = "How many")]
    pub quantity: u32,
}
```

The descriptions are for the people who write the templates.

## 2. An example and the first texts

```rust
impl OrderPlaced {
    fn example() -> Self {
        Self {
            customer: Recipient::new("olena@example.com").name("Olena").locale("uk"),
            order: Order {
                number: "1042".into(),
                total: 1250.5,
                placed_at: "2026-12-03T10:15:00Z".parse().expect("a moment"),
                items: vec![Item { name: "Lamp".into(), quantity: 2 }],
            },
        }
    }

    fn defaults() -> Vec<DefaultTemplate> {
        vec![
            DefaultTemplate::document("Invoice")
                .content("en", "", "<h1>Invoice {{ order.number }}</h1>")
                .content("uk", "", "<h1>Рахунок {{ order.number }}</h1>")
                .filename("invoice-{{ order.number }}"),
            DefaultTemplate::mail("Confirmation")
                .content("en", "Order {{ order.number }}", "<p>Thank you, {{ customer.name }}!</p>")
                .content("uk", "Замовлення {{ order.number }}", "<p>Дякуємо, {{ customer.name }}!</p>")
                .to(["customer"])
                .cc(["Accounting <accounting@example.com>"])
                .attach_document("Invoice"),
        ]
    }
}
```

`example` is what people see in previews. `defaults` are the templates the type begins with. Put them into the database, for example on every
deploy:

```shell
laravel template-engine:install-defaults
```

It makes the missing ones and never touches a template somebody changed.

## 3. Send

```rust
laravel_template_engine::send(OrderPlaced { customer, order }).await?;
```

Olena gets the email in Ukrainian with the invoice as a PDF, and accounting gets a copy.

From here nobody needs you to change the text, add a language, write accounting an email of its own or stop the copy.
