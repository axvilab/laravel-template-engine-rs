mod support;

use laravel::config::database::ConnectionConfig;
use laravel::testing::prelude::*;
use laravel_template_engine::transfer::{self, ExportFile, ImportOptions, Outcome};
use laravel_template_engine::{DocumentFormat, Settings, Template, TemplateInput, templates};
use support::{app, confirmation, on_each_database};

fn invoice() -> TemplateInput {
    let mut input = TemplateInput::document("order.placed", "Invoice").content("en", "", "<h1>{{ order.number }}</h1>");
    if let Settings::Document(document) = &mut input.settings {
        document.format = DocumentFormat::Html;
        document.filename = "invoice".into();
    }
    input
}

/// The confirmation, attaching the invoice with key `invoice_id`.
fn confirmation_with(invoice_id: i64) -> TemplateInput {
    let mut input = confirmation();
    if let Settings::Mail(mail) = &mut input.settings {
        mail.attach_documents = vec![invoice_id];
    }
    input
}

fn outcomes(report: &transfer::ImportReport) -> Vec<(String, Outcome)> {
    report
        .entries
        .iter()
        .map(|e| (e.name.clone(), e.outcome.clone()))
        .collect()
}

async fn moves_templates_with_their_attachments(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = app(connection).await?;
    app.scope(async || {
        let invoice = templates::create(invoice()).await?;
        templates::create(confirmation_with(invoice.id)).await?;
        let file = transfer::export(None).await?;
        assert_eq!(file.templates.len(), 2);
        assert_eq!(file.templates[0].name, "Invoice", "documents come first");
        assert_eq!(
            file.templates[1].attach_documents,
            vec!["Invoice".to_owned()],
            "attachments by name"
        );
        assert!(file.templates[1].settings.get("attach_documents").is_none());

        // Another environment: an empty table, and keys that will differ.
        Template::query().delete().await?;
        let report = transfer::import(&file, ImportOptions::default()).await?;
        assert_eq!(
            outcomes(&report),
            vec![
                ("Invoice".into(), Outcome::Created),
                ("Confirmation".into(), Outcome::Created)
            ]
        );
        let invoice = Template::query()
            .filter(Template::name.eq("Invoice"))
            .first()
            .await?
            .unwrap();
        let confirmation = Template::query()
            .filter(Template::name.eq("Confirmation"))
            .first()
            .await?
            .unwrap();
        let Settings::Mail(mail) = confirmation.typed_settings()? else {
            panic!("an email")
        };
        assert_eq!(mail.attach_documents, vec![invoice.id], "the name became the new key");
        assert_eq!(confirmation.content.0, support::confirmation().content);
        Ok(())
    })
    .await
}

async fn keeps_or_overwrites_existing_templates(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = app(connection).await?;
    app.scope(async || {
        let template = templates::create(confirmation()).await?;
        let mut file = transfer::export(None).await?;
        file.templates[0].content.get_mut("en").unwrap().subject = "From staging".into();

        let report = transfer::import(&file, ImportOptions::default()).await?;
        assert_eq!(outcomes(&report), vec![("Confirmation".into(), Outcome::Kept)]);
        let stored = Template::find(template.id).await?.unwrap();
        assert_eq!(
            stored.content.0["en"].subject, "Order {{ order.number }}",
            "production's edit is kept"
        );

        let report = transfer::import(
            &file,
            ImportOptions {
                overwrite: true,
                dry_run: false,
            },
        )
        .await?;
        assert_eq!(outcomes(&report), vec![("Confirmation".into(), Outcome::Updated)]);
        let stored = Template::find(template.id).await?.unwrap();
        assert_eq!(stored.content.0["en"].subject, "From staging");
        assert_eq!(Template::query().count().await?, 1);
        Ok(())
    })
    .await
}

async fn dry_runs_change_nothing(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = app(connection).await?;
    app.scope(async || {
        let invoice = templates::create(invoice()).await?;
        templates::create(confirmation_with(invoice.id)).await?;
        let file = transfer::export(None).await?;
        Template::query().delete().await?;

        let options = ImportOptions {
            overwrite: false,
            dry_run: true,
        };
        let report = transfer::import(&file, options).await?;
        assert_eq!(
            outcomes(&report),
            vec![
                ("Invoice".into(), Outcome::Created),
                ("Confirmation".into(), Outcome::Created)
            ],
            "the email may attach the invoice the same file brings"
        );
        assert_eq!(Template::query().count().await?, 0);
        Ok(())
    })
    .await
}

async fn leaves_out_templates_that_dont_fit(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = app(connection).await?;
    app.scope(async || {
        templates::create(confirmation()).await?;
        let mut file = transfer::export(None).await?;
        let mut broken = file.templates[0].clone();
        broken.name = "Broken".into();
        broken.content.get_mut("en").unwrap().body = "{{ order.nubmer }}".into();
        let mut unknown = file.templates[0].clone();
        unknown.name = "From another app".into();
        unknown.type_key = "invoice.paid".into();
        let mut bad_settings = file.templates[0].clone();
        bad_settings.name = "Bad settings".into();
        bad_settings.settings = serde_json::json!({ "to": "customer" });
        file.templates.extend([broken, unknown, bad_settings]);
        Template::query().delete().await?;

        let report = transfer::import(&file, ImportOptions::default()).await?;
        assert!(report.has_failures());
        let codes: Vec<(String, Vec<&str>)> = report
            .entries
            .iter()
            .map(|e| match &e.outcome {
                Outcome::Failed(issues) => (e.name.clone(), issues.iter().map(|i| i.code).collect()),
                other => (
                    e.name.clone(),
                    vec![if *other == Outcome::Created { "created" } else { "other" }],
                ),
            })
            .collect();
        assert_eq!(
            codes,
            vec![
                ("Confirmation".into(), vec!["created"]),
                ("Broken".into(), vec!["unknown_variable"]),
                ("From another app".into(), vec!["unknown_type"]),
                ("Bad settings".into(), vec!["invalid_settings"]),
            ]
        );
        assert_eq!(Template::query().count().await?, 1);
        Ok(())
    })
    .await
}

async fn the_commands_export_and_import_files(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = app(connection).await?;
    app.scope(async || templates::create(confirmation()).await.map(|_| ()))
        .await?;
    let path = std::env::temp_dir().join(format!("template-engine-{}.json", std::process::id()));
    let path = path.to_string_lossy().into_owned();

    app.command(&format!("template-engine:export --type order.placed --path {path}"))
        .await
        .assert_successful();
    let file: ExportFile = serde_json::from_str(&std::fs::read_to_string(&path)?)?;
    assert_eq!(file.templates.len(), 1);

    app.command(&format!("template-engine:import {path}"))
        .await
        .assert_successful();
    app.command(&format!("template-engine:import {path} --overwrite --dry-run"))
        .await
        .assert_successful()
        .assert_error_output_contains("Would update order.placed: Confirmation");

    let mut broken = file.clone();
    broken.templates[0].type_key = "nope".into();
    std::fs::write(&path, serde_json::to_string(&broken)?)?;
    app.command(&format!("template-engine:import {path}"))
        .await
        .assert_exit_code(1);
    std::fs::remove_file(&path)?;
    Ok(())
}

on_each_database! {
    moves_templates_with_their_attachments => "template_engine_transfer",
    keeps_or_overwrites_existing_templates => "template_engine_overwrite",
    dry_runs_change_nothing => "template_engine_dry_run",
    leaves_out_templates_that_dont_fit => "template_engine_invalid_import",
    the_commands_export_and_import_files => "template_engine_commands",
}

#[tokio::test]
async fn newer_formats_are_refused() -> laravel::Result<()> {
    let app = support::sqlite_app().await?;
    let file = ExportFile {
        format: transfer::FORMAT + 1,
        templates: Vec::new(),
    };
    let error = app
        .scope(async || transfer::import(&file, ImportOptions::default()).await)
        .await
        .unwrap_err();
    assert!(error.to_string().contains("newer"), "{error}");
    Ok(())
}
