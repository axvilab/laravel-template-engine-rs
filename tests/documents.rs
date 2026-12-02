mod support;

use laravel::config::database::ConnectionConfig;
use laravel_template_engine::templates::{self, Preview};
use laravel_template_engine::{DocumentFormat, Orientation, Settings, TemplateError, TemplateInput};
use support::{OrderPlaced, app, on_each_database};

fn invoice(name: &str, format: DocumentFormat) -> TemplateInput {
    let mut input = TemplateInput::document("order.placed", name)
        .content(
            "en",
            "",
            "<h1>Invoice {{ order.number }}</h1><p>{{ customer.name }}</p>",
        )
        .content("uk", "", "<h1>Рахунок {{ order.number }}</h1>");
    if let Settings::Document(document) = &mut input.settings {
        document.format = format;
        document.filename = "Invoice {{ order.number }}/../x".into();
        document.orientation = Orientation::Landscape;
    }
    input
}

async fn renders_html_documents(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = app(connection).await?;
    app.scope(async || {
        templates::create(invoice("Invoice", DocumentFormat::Html)).await?;
        let document = laravel_template_engine::document(&OrderPlaced::example())
            .locale("uk")
            .render()
            .await?;
        assert_eq!(document.filename, "Invoice 1042-..-x.html", "no folders in file names");
        assert_eq!(document.content_type, "text/html; charset=utf-8");
        assert_eq!(document.locale, "uk");
        assert!(
            String::from_utf8(document.bytes.clone())
                .unwrap()
                .contains("Рахунок 1042")
        );

        let download = document.into_download();
        let _ = download;
        Ok(())
    })
    .await
}

async fn chooses_among_several_documents(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = app(connection).await?;
    app.scope(async || {
        let none = laravel_template_engine::document(&OrderPlaced::example())
            .render()
            .await
            .unwrap_err();
        assert!(matches!(
            none.downcast_ref::<TemplateError>(),
            Some(TemplateError::NoDocument { found: 0, .. })
        ));

        templates::create(invoice("Invoice", DocumentFormat::Html)).await?;
        let act = templates::create(invoice("Act", DocumentFormat::Html)).await?;
        let two = laravel_template_engine::document(&OrderPlaced::example())
            .render()
            .await
            .unwrap_err();
        assert!(matches!(
            two.downcast_ref::<TemplateError>(),
            Some(TemplateError::NoDocument { found: 2, .. })
        ));

        let named = laravel_template_engine::document(&OrderPlaced::example())
            .named("Act")
            .render()
            .await?;
        assert!(named.html.contains("Invoice 1042"));
        let by_id = laravel_template_engine::document(&OrderPlaced::example())
            .template(act.id)
            .render()
            .await?;
        assert_eq!(by_id.filename, named.filename);
        Ok(())
    })
    .await
}

on_each_database! {
    renders_html_documents => "template_engine_documents",
    chooses_among_several_documents => "template_engine_choose",
}

#[cfg(feature = "pdf")]
#[tokio::test]
async fn renders_pdf_documents() -> laravel::Result<()> {
    let app = support::sqlite_app().await?;
    app.scope(async || {
        templates::create(invoice("Invoice", DocumentFormat::Pdf)).await?;
        let document = laravel_template_engine::document(&OrderPlaced::example())
            .render()
            .await?;
        assert!(document.bytes.starts_with(b"%PDF"), "a PDF");
        assert_eq!(document.content_type, "application/pdf");
        assert!(document.filename.to_ascii_lowercase().ends_with(".pdf"));
        Ok(())
    })
    .await
}

#[cfg(not(feature = "pdf"))]
#[tokio::test]
async fn pdf_needs_the_feature() -> laravel::Result<()> {
    let app = support::sqlite_app().await?;
    let error = app
        .scope(async || templates::create(invoice("Invoice", DocumentFormat::Pdf)).await)
        .await
        .unwrap_err();
    assert_eq!(
        error.downcast_ref::<TemplateError>().unwrap().issues()[0].code,
        "pdf_disabled"
    );
    Ok(())
}

#[tokio::test]
async fn previews_documents_with_the_example() -> laravel::Result<()> {
    let app = support::sqlite_app().await?;
    let preview = app
        .scope(async || templates::preview(&invoice("Invoice", DocumentFormat::Html), Some("en")).await)
        .await?;
    let Preview::Document(document) = preview else {
        panic!("a document")
    };
    assert!(document.html.contains("<p>Olena</p>"));
    Ok(())
}
