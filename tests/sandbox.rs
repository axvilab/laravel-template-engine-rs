mod support;

use laravel::config::database::ConnectionConfig;
use laravel::testing::prelude::*;
use laravel_template_engine::templates::{self, Preview};
use laravel_template_engine::{TemplateEngineConfig, TemplateError, TemplateInput};
use support::{configure, confirmation, sqlite_app};

fn with_body(body: &str) -> TemplateInput {
    confirmation().content("en", "Order {{ order.number }}", body)
}

/// The rendered HTML body, or the render error's message.
async fn render(app: &Application, body: &str) -> Result<String, String> {
    let input = with_body(body);
    let preview = app
        .scope(async move || templates::preview(&input, Some("en")).await)
        .await;
    match preview {
        Ok(Preview::Mail(mail)) => Ok(mail.html),
        Ok(Preview::Document(_)) => Err("a document".to_owned()),
        Err(error) => match error.downcast_ref::<TemplateError>() {
            Some(TemplateError::Render(message)) => Err(message.clone()),
            _ => Err(error.to_string()),
        },
    }
}

#[tokio::test]
async fn values_are_escaped_in_html() -> laravel::Result<()> {
    let app = sqlite_app().await?;
    let html = render(&app, "{% for item in order.items %}<b>{{ item.name }}</b>{% endfor %}")
        .await
        .unwrap();
    assert!(html.contains("<b>Bulb &lt;LED&gt;</b>"), "{html}");
    Ok(())
}

#[tokio::test]
async fn huge_ranges_are_refused() -> laravel::Result<()> {
    let app = sqlite_app().await?;
    let error = render(&app, "{% for i in range(1000000000) %}x{% endfor %}")
        .await
        .unwrap_err();
    assert!(error.contains("range can't make more than"), "{error}");
    Ok(())
}

#[tokio::test]
async fn endless_work_runs_out_of_fuel() -> laravel::Result<()> {
    let app = sqlite_app().await?;
    let body = "{% for i in range(10000) %}{% for j in range(10000) %}{% endfor %}{% endfor %}";
    let error = render(&app, body).await.unwrap_err();
    assert!(error.contains("too much work"), "{error}");
    Ok(())
}

#[tokio::test]
async fn huge_output_is_cut_off() -> laravel::Result<()> {
    let app = sqlite_app().await?;
    // 4 MB of text, past the 2 MB limit.
    let error = render(&app, "{{ order.number * 1000000 }}").await.unwrap_err();
    assert!(error.contains("longer than the limit"), "{error}");

    // 4 GB would be allocated at once: fuel stops it before that.
    let error = render(&app, "{{ order.number * 1000000000 }}").await.unwrap_err();
    assert!(error.contains("too much work"), "{error}");
    Ok(())
}

#[tokio::test]
async fn slow_renders_stop_at_the_time_limit() -> laravel::Result<()> {
    let mut connection = ConnectionConfig::new("sqlite::memory:");
    connection.max_connections = 1;
    let app = configure(connection)
        .with_config(|config, _| config.section_mut::<TemplateEngineConfig>().timeout_ms = 0)
        .create();
    app.command("migrate").await.assert_successful();
    let error = render(&app, "{% for item in order.items %}{{ item.name }}{% endfor %}")
        .await
        .unwrap_err();
    assert!(error.contains("takes too long"), "{error}");
    Ok(())
}

#[tokio::test]
async fn the_applications_filters_work() -> laravel::Result<()> {
    let app = sqlite_app().await?;
    assert_eq!(
        render(&app, "{{ order.number | sku }}").await.unwrap(),
        "<html><head></head><body>SKU-1042</body></html>"
    );
    Ok(())
}

#[tokio::test]
async fn templates_see_only_the_types_data() -> laravel::Result<()> {
    let app = sqlite_app().await?;
    for body in [
        "{{ app_name }}",
        "{{ config }}",
        "{{ env }}",
        "{{ self }}",
        "{{ range.__class__ }}",
    ] {
        let input = with_body(body);
        let issues = app.scope(async move || templates::check(&input).await).await?;
        assert!(!issues.is_empty(), "{body} should be refused");
    }
    Ok(())
}
