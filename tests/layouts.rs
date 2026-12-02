mod support;

use laravel::config::database::ConnectionConfig;
use laravel::mail::Message;
use laravel_template_engine::templates::{self, Preview};
use laravel_template_engine::{DocumentFormat, Issue, Layout, Margins, Settings, TemplateInput};
use support::{OrderPlaced, app, confirmation, on_each_database, sqlite_app};

fn with_layout(mut input: TemplateInput, layout: &str) -> TemplateInput {
    match &mut input.settings {
        Settings::Mail(mail) => mail.layout = Some(layout.into()),
        Settings::Document(document) => document.layout = Some(layout.into()),
        _ => {}
    }
    input
}

fn document() -> TemplateInput {
    let mut input = TemplateInput::document("order.placed", "Invoice").content(
        "en",
        "",
        "{% for item in order.items %}<p>{{ item.name }}</p>{% endfor %}",
    );
    if let Settings::Document(settings) = &mut input.settings {
        settings.format = DocumentFormat::Html;
        settings.filename = "invoice".into();
        settings.font_family = Some("Times New Roman".into());
        settings.font_size = Some(12.0);
        settings.line_height = Some(1.15);
    }
    input
}

async fn issues(input: TemplateInput) -> Vec<Issue> {
    let app = sqlite_app().await.expect("the application starts");
    app.scope(async move || templates::check(&input).await)
        .await
        .expect("the check runs")
}

async fn emails_go_into_their_layout(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = app(connection).await?;
    app.scope(async || {
        let body = "{% for item in order.items %}<p>{{ item.name }}</p>{% endfor %}";
        templates::create(with_layout(confirmation().content("en", "Order", body), "brand")).await?;
        let mail = laravel::mail::fake();
        let mut order = OrderPlaced::example();
        order.customer.locale = Some("en".into());
        laravel_template_engine::send(order).await?;

        let sent = mail.sent::<Message>();
        let html = sent[0].html().unwrap();
        assert!(html.contains("ACME") && html.contains("lang=en"), "{html}");
        assert!(
            html.contains("style=\"color: #00aa66;\""),
            "the layout's CSS is inlined: {html}"
        );
        assert!(
            html.contains("<p>Bulb &lt;LED&gt;</p>"),
            "the text is escaped once, not twice: {html}"
        );
        assert!(sent[0].text().unwrap().contains("ACME"));
        Ok(())
    })
    .await
}

on_each_database! {
    emails_go_into_their_layout => "template_engine_layouts",
}

#[tokio::test]
async fn documents_get_their_layout_and_base_style() -> laravel::Result<()> {
    let app = sqlite_app().await?;
    let input = with_layout(document(), "brand");
    let preview = app.scope(async || templates::preview(&input, Some("en")).await).await?;
    let Preview::Document(document) = preview else {
        panic!("a document")
    };
    let html = String::from_utf8(document.bytes).unwrap();
    assert!(html.starts_with(
        r#"<style>body, p, td, th, li { font-family: "Times New Roman"; font-size: 12pt; line-height: 1.15 }</style>"#
    ));
    assert!(html.contains("ACME") && html.contains("<p>Lamp</p>"), "{html}");
    Ok(())
}

#[tokio::test]
async fn previews_show_the_layout() -> laravel::Result<()> {
    let app = sqlite_app().await?;
    let input = with_layout(confirmation(), "brand");
    let preview = app.scope(async || templates::preview(&input, Some("uk")).await).await?;
    let Preview::Mail(mail) = preview else {
        panic!("an email")
    };
    assert!(
        mail.html.contains("ACME") && mail.html.contains("lang=uk"),
        "{}",
        mail.html
    );
    Ok(())
}

#[tokio::test]
async fn unknown_layouts_are_refused_with_a_hint() {
    let found = issues(with_layout(confirmation(), "brnd")).await;
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].field.as_str(), found[0].code),
        ("settings.layout", "unknown_layout")
    );
    assert_eq!(found[0].suggestion.as_deref(), Some("brand"));
}

#[tokio::test]
async fn document_style_settings_are_checked() {
    let mut input = document();
    if let Settings::Document(settings) = &mut input.settings {
        settings.margins = Margins {
            top: -1.0,
            ..Margins::all(10.0)
        };
        settings.font_size = Some(200.0);
        settings.line_height = Some(9.0);
        settings.font_family = Some("Arial; } </style><script>".into());
    }
    let found = issues(input).await;
    let codes: Vec<(&str, &str)> = found.iter().map(|i| (i.field.as_str(), i.code)).collect();
    assert_eq!(
        codes,
        vec![
            ("settings.margins.top", "out_of_range"),
            ("settings.font_size", "out_of_range"),
            ("settings.line_height", "out_of_range"),
            ("settings.font_family", "invalid_font"),
        ]
    );
}

#[tokio::test]
async fn the_editor_lists_the_layouts() -> laravel::Result<()> {
    let app = sqlite_app().await?;
    let schema = app
        .scope(async || laravel_template_engine::editor::schema().await)
        .await?;
    assert_eq!(schema["layouts"], serde_json::json!(["brand"]));
    Ok(())
}

#[test]
#[should_panic(expected = "doesn't show `{{ content }}`")]
fn a_layout_must_show_the_content() {
    let _ = Layout::new("empty", "<p>Nothing here</p>");
}

#[test]
#[should_panic(expected = "isn't a valid template")]
fn a_layout_must_parse() {
    let _ = Layout::new("broken", "{{ content ");
}

#[cfg(feature = "pdf")]
#[tokio::test]
async fn pdfs_use_the_margins_and_the_layout() -> laravel::Result<()> {
    let app = sqlite_app().await?;
    let mut input = with_layout(document(), "brand");
    if let Settings::Document(settings) = &mut input.settings {
        settings.format = DocumentFormat::Pdf;
        settings.margins = Margins::all(30.0);
    }
    let preview = app.scope(async || templates::preview(&input, Some("en")).await).await?;
    let Preview::Document(document) = preview else {
        panic!("a document")
    };
    assert!(document.bytes.starts_with(b"%PDF"));
    Ok(())
}
