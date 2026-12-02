mod support;

use laravel::testing::prelude::*;
use laravel_template_engine::templates::{self, Preview};
use laravel_template_engine::{Content, TemplateInput};
use support::{confirmation, sqlite_app};

/// Renders `body` in `locale`, with spaces of every kind written as plain spaces.
async fn render(app: &Application, locale: &str, body: &str) -> String {
    let mut input: TemplateInput = confirmation();
    input.content.clear();
    input.content.insert(locale.to_owned(), Content::new("Order", body));
    let preview = app
        .scope(async move || templates::preview(&input, Some(locale)).await)
        .await;
    let Ok(Preview::Mail(mail)) = preview else {
        panic!("{body} didn't render: {preview:?}")
    };
    mail.text.replace(['\u{a0}', '\u{202f}'], " ")
}

#[tokio::test]
async fn money_follows_the_language() -> laravel::Result<()> {
    let app = sqlite_app().await?;
    assert_eq!(
        render(&app, "uk", "{{ order.total | money(\"UAH\") }}").await,
        "1 250,50 ₴"
    );
    assert_eq!(
        render(&app, "uk", "{{ order.total | money(\"EUR\") }}").await,
        "1 250,50 €"
    );
    assert_eq!(
        render(&app, "en", "{{ order.total | money(\"USD\") }}").await,
        "$1,250.50"
    );
    assert_eq!(
        render(&app, "pl", "{{ order.total | money(\"PLN\") }}").await,
        "1250,50 zł"
    );
    // TEMPLATE_ENGINE_CURRENCY, USD by default.
    assert_eq!(render(&app, "en", "{{ 3 | money }}").await, "$3.00");
    Ok(())
}

#[tokio::test]
async fn numbers_follow_the_language() -> laravel::Result<()> {
    let app = sqlite_app().await?;
    assert_eq!(
        render(&app, "uk", "{{ 1250 | number }} {{ order.total | number(1) }}").await,
        "1 250 1 250,5"
    );
    assert_eq!(render(&app, "en", "{{ 1250 | number(2) }}").await, "1,250.00");
    Ok(())
}

#[tokio::test]
async fn dates_have_month_names_in_the_language() -> laravel::Result<()> {
    let app = sqlite_app().await?;
    assert_eq!(
        render(&app, "uk", "{{ order.placed_at | date(\"%d %B %Y\") }}").await,
        "03 грудня 2026"
    );
    assert_eq!(
        render(&app, "en", "{{ order.placed_at | date(\"%d %B %Y, %H:%M\") }}").await,
        "03 December 2026, 10:15"
    );
    assert_eq!(
        render(&app, "pl", "{{ order.placed_at | date(\"%d %B %Y\") }}").await,
        "03 grudnia 2026"
    );
    assert_eq!(
        render(&app, "en", "{{ \"2026-01-05\" | date(\"%d.%m.%Y\") }}").await,
        "05.01.2026"
    );
    Ok(())
}

#[tokio::test]
async fn plural_picks_the_form_by_the_languages_rules() -> laravel::Result<()> {
    let app = sqlite_app().await?;
    let uk = "{% for n in [1, 2, 5, 11, 21, 22, 25] %}{{ n }} {{ n | plural(\"товар\", \"товари\", \"товарів\") }};{% endfor %}";
    assert_eq!(
        render(&app, "uk", uk).await,
        "1 товар;2 товари;5 товарів;11 товарів;21 товар;22 товари;25 товарів;"
    );
    let en = "{% for n in [0, 1, 2] %}{{ n }} {{ n | plural(\"item\", \"items\") }};{% endfor %}";
    assert_eq!(render(&app, "en", en).await, "0 items;1 item;2 items;");
    let pl =
        "{% for n in [1, 3, 5, 22] %}{{ n }} {{ n | plural(\"produkt\", \"produkty\", \"produktów\") }};{% endfor %}";
    assert_eq!(
        render(&app, "pl", pl).await,
        "1 produkt;3 produkty;5 produktów;22 produkty;"
    );
    Ok(())
}

#[tokio::test]
async fn standard_filters_work() -> laravel::Result<()> {
    let app = sqlite_app().await?;
    let body = "{{ customer.name | upper }} {{ order.note | default(\"—\") }} {{ order.items | length }} {{ order.total | round }}";
    assert_eq!(render(&app, "en", body).await, "OLENA — 2 1250.0");
    Ok(())
}
