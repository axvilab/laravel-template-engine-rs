mod support;

use laravel::config::database::ConnectionConfig;
use laravel::mail::Message;
#[cfg(feature = "pdf")]
use laravel::testing::prelude::*;
use laravel_template_engine::templates::{self, Preview};
use laravel_template_engine::{DocumentFormat, Issue, Settings, TemplateInput};
use support::{OrderPlaced, app, confirmation, on_each_database, sqlite_app};

fn mail(body: &str) -> TemplateInput {
    confirmation().content("en", "Order {{ order.number }}", body)
}

fn document(body: &str, format: DocumentFormat) -> TemplateInput {
    let mut input = TemplateInput::document("order.placed", "Invoice").content("en", "", body);
    if let Settings::Document(settings) = &mut input.settings {
        settings.format = format;
        settings.filename = "invoice".into();
    }
    input
}

async fn issues(input: TemplateInput) -> Vec<Issue> {
    let app = sqlite_app().await.expect("the application starts");
    app.scope(async move || templates::check(&input).await)
        .await
        .expect("the check runs")
}

#[tokio::test]
async fn registered_and_data_pictures_pass_the_check() {
    let body =
        r#"<img src="logo" alt="Acme"><img src='data:image/png;base64,iVBORw0KGgo='><img src="{{ customer.email }}">"#;
    assert_eq!(issues(mail(body)).await, vec![]);
    assert_eq!(
        issues(mail(r#"<img src="https://cdn.example.com/logo.png">"#)).await,
        vec![],
        "email clients load them"
    );
}

#[tokio::test]
async fn unknown_pictures_are_refused_with_a_hint() {
    let found = issues(mail("<p>Hi</p>\n<p><img src=\"lgo\"></p>")).await;
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].code, "unknown_image");
    assert_eq!(found[0].suggestion.as_deref(), Some("logo"));
    assert_eq!((found[0].line, found[0].column), (Some(2), Some(14)));

    let found = issues(mail(r#"<img src="/etc/passwd">"#)).await;
    assert_eq!(found[0].code, "unknown_image", "no files from the server");
}

#[tokio::test]
async fn pdfs_dont_load_pictures_from_the_internet() {
    let found = issues(document(
        r#"<img src="https://cdn.example.com/logo.png">"#,
        DocumentFormat::Pdf,
    ))
    .await;
    let codes: Vec<&str> = found.iter().map(|i| i.code).filter(|c| *c != "pdf_disabled").collect();
    assert_eq!(codes, vec!["remote_image"]);
    let found = issues(document(
        r#"<img src="https://cdn.example.com/logo.png">"#,
        DocumentFormat::Html,
    ))
    .await;
    assert_eq!(found, vec![]);
}

#[tokio::test]
async fn previews_show_pictures_as_data_uris() -> laravel::Result<()> {
    let app = sqlite_app().await?;
    let preview = app
        .scope(async || templates::preview(&mail(r#"<img src="logo">"#), Some("en")).await)
        .await?;
    let Preview::Mail(rendered) = preview else {
        panic!("an email")
    };
    assert!(
        rendered.html.contains("src=\"data:image/png;base64,iVBOR"),
        "{}",
        rendered.html
    );

    let input = document(r#"<img src="logo">"#, DocumentFormat::Html);
    let preview = app.scope(async || templates::preview(&input, Some("en")).await).await?;
    let Preview::Document(document) = preview else {
        panic!("a document")
    };
    assert!(
        String::from_utf8(document.bytes)
            .unwrap()
            .contains("data:image/png;base64,")
    );
    Ok(())
}

#[tokio::test]
async fn the_editor_lists_the_pictures() -> laravel::Result<()> {
    let app = sqlite_app().await?;
    let schema = app
        .scope(async || laravel_template_engine::editor::schema().await)
        .await?;
    assert_eq!(schema["images"][0]["name"], "logo");
    assert_eq!(schema["images"][0]["content_type"], "image/png");
    Ok(())
}

async fn emails_attach_the_pictures_they_show(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = app(connection).await?;
    app.scope(async || {
        // Only the English text shows the logo, twice.
        templates::create(mail(r#"<p><img src="logo" alt="Acme"> <img src="logo"></p>"#)).await?;
        let mail = laravel::mail::fake();
        let mut order = OrderPlaced::example();
        order.customer.locale = Some("en".into());
        laravel_template_engine::send(order).await?;
        laravel_template_engine::send(OrderPlaced::example()).await?;

        let sent = mail.sent::<Message>();
        let english = sent
            .iter()
            .find(|m| m.subject() == "Order 1042")
            .expect("the English email");
        let html = english.html().unwrap();
        assert_eq!(html.matches("src=\"cid:logo\"").count(), 2, "{html}");
        let attached: Vec<(&str, Option<&str>)> = english
            .attachments()
            .iter()
            .map(|a| (a.file_name(), a.content_id()))
            .collect();
        assert_eq!(attached, vec![("logo.png", Some("logo"))], "attached once");

        let ukrainian = sent
            .iter()
            .find(|m| m.subject() == "Замовлення 1042")
            .expect("the Ukrainian email");
        assert!(ukrainian.attachments().is_empty(), "no picture, nothing attached");
        Ok(())
    })
    .await
}

on_each_database! {
    emails_attach_the_pictures_they_show => "template_engine_images",
}

#[cfg(feature = "pdf")]
async fn pdf(body: &str) -> laravel::Result<Vec<u8>> {
    let app = sqlite_app().await?;
    let input = document(body, DocumentFormat::Pdf);
    let preview = app.scope(async || templates::preview(&input, Some("en")).await).await?;
    let Preview::Document(document) = preview else {
        panic!("a document")
    };
    Ok(document.bytes)
}

#[cfg(feature = "pdf")]
fn has_image(pdf: &[u8]) -> bool {
    pdf.windows(b"/Subtype /Image".len()).any(|w| w == b"/Subtype /Image")
        || pdf.windows(b"/Subtype/Image".len()).any(|w| w == b"/Subtype/Image")
}

#[cfg(feature = "pdf")]
#[tokio::test]
async fn pdfs_show_registered_and_data_pictures() -> laravel::Result<()> {
    assert!(!has_image(&pdf("<p>No picture</p>").await?));
    assert!(has_image(
        &pdf(r#"<p><img src="logo" style="width: 20mm; height: 20mm"></p>"#).await?
    ));
    let data = format!(
        r#"<p><img src="data:image/png;base64,{}" style="width: 20mm; height: 20mm"></p>"#,
        {
            use base64::Engine;
            base64::engine::general_purpose::STANDARD.encode(support::png())
        }
    );
    assert!(has_image(&pdf(&data).await?));
    Ok(())
}

#[cfg(feature = "pdf")]
#[tokio::test]
async fn pdfs_never_read_files_named_by_the_data() -> laravel::Result<()> {
    // The check can't see a picture that comes from the data, so the renderer must not load it.
    let pdf = pdf(r#"<p><img src="{{ order.note | default('/usr/share/pixmaps/debian-logo.png') }}" style="width: 20mm; height: 20mm"></p>"#).await?;
    assert!(!has_image(&pdf));
    Ok(())
}

#[cfg(feature = "pdf")]
#[tokio::test]
async fn pdfs_use_registered_fonts() -> laravel::Result<()> {
    use laravel_template_engine::TemplateEngineServiceProvider;

    let path = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf";
    let Ok(font) = std::fs::read(path) else {
        eprintln!("skipped: {path} isn't installed");
        return Ok(());
    };
    let mut connection = ConnectionConfig::new("sqlite::memory:");
    connection.max_connections = 1;
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_config(move |config, _| {
            config.database.default = "app".into();
            config.database.add_connection("app", connection);
        })
        .with_providers(move |providers| {
            providers.add(TemplateEngineServiceProvider::new().font("Brand", font.clone()));
        })
        .create();
    let input = document(
        r#"<p style="font-family: Brand">Рахунок {{ order.number }}</p>"#,
        DocumentFormat::Pdf,
    );
    let preview = app.scope(async || templates::preview(&input, Some("en")).await).await?;
    let Preview::Document(document) = preview else {
        panic!("a document")
    };
    let named = |name: &[u8]| document.bytes.windows(name.len()).any(|w| w == name);
    assert!(named(b"DejaVuSansMono"), "the registered font is embedded");
    Ok(())
}
