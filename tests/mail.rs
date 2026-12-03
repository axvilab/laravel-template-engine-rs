mod support;

use laravel::config::database::ConnectionConfig;
use laravel::mail::Message;
use laravel::model::{Created, Updated};
use laravel::testing::prelude::*;
use laravel_template_engine::events::{TemplateMessageFailed, TemplateMessageSent, TemplateRendered};
use laravel_template_engine::{
    DocumentFormat, Kind, MailAttachment, Recipient, SendTemplateMail, Settings, Template, TemplateEngineConfig,
    TemplateError, TemplateInput, templates,
};
use support::{OrderPlaced, app, configure, confirmation, on_each_database};

fn accounting() -> TemplateInput {
    let mut input = TemplateInput::mail("order.placed", "For accounting").content(
        "en",
        "New order {{ order.number }}",
        "<style>.total { font-weight: bold }</style><p class=\"total\">{{ order.total | money(\"UAH\") }}</p>",
    );
    if let Settings::Mail(mail) = &mut input.settings {
        mail.to = vec!["accounting@example.com".into()];
        mail.from = Some("Shop <shop@example.com>".into());
    }
    input
}

fn invoice() -> TemplateInput {
    let mut input = TemplateInput::document("order.placed", "Invoice")
        .content("en", "", "<h1>Invoice {{ order.number }}</h1>")
        .content("uk", "", "<h1>Рахунок {{ order.number }}</h1>");
    if let Settings::Document(document) = &mut input.settings {
        document.format = DocumentFormat::Html;
        document.filename = "invoice-{{ order.number }}".into();
    }
    input
}

async fn sends_every_active_template_to_its_recipients(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = app(connection).await?;
    app.scope(async || {
        templates::create(confirmation()).await?;
        templates::create(accounting()).await?;
        let mut inactive = accounting();
        inactive.name = "Old".into();
        inactive.is_active = false;
        templates::create(inactive).await?;

        let mail = laravel::mail::fake();
        let queued = laravel_template_engine::send(OrderPlaced::example()).await?;
        assert_eq!(queued, 2);

        let sent = mail.sent::<Message>();
        assert_eq!(sent.len(), 2);
        let customer = sent
            .iter()
            .find(|m| m.has_to("olena@example.com"))
            .expect("the customer's email");
        assert_eq!(customer.subject(), "Замовлення 1042", "the customer reads Ukrainian");
        assert!(customer.has_cc("accounting@example.com"));
        assert!(customer.html().unwrap().contains("Дякуємо, Olena!"));
        assert!(customer.text().unwrap().contains("Дякуємо, Olena!"));

        let accounting = sent
            .iter()
            .find(|m| m.has_to("accounting@example.com"))
            .expect("accounting's email");
        assert_eq!(accounting.subject(), "New order 1042");
        assert_eq!(accounting.from().email(), "shop@example.com");
        let html = accounting.html().unwrap();
        assert!(
            html.contains("style=\"font-weight: bold;\""),
            "the CSS is inlined: {html}"
        );
        assert!(!html.contains("<style>"), "{html}");
        assert!(
            accounting.text().unwrap().contains("1,250.50"),
            "{:?}",
            accounting.text()
        );
        Ok(())
    })
    .await
}

async fn falls_back_to_the_default_language(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = app(connection).await?;
    app.scope(async || {
        templates::create(confirmation()).await?;
        let mail = laravel::mail::fake();
        for locale in ["de", "uk-UA", "EN"] {
            let mut order = OrderPlaced::example();
            order.customer = Recipient::new(format!("{locale}@example.com"))
                .name("Olena")
                .locale(locale);
            laravel_template_engine::send(order).await?;
        }
        let mut customer = Recipient::new("none@example.com");
        customer.name = Some("Olena".into());
        laravel_template_engine::send(OrderPlaced {
            customer,
            ..OrderPlaced::example()
        })
        .await?;

        let subject = |email: &str| {
            mail.sent::<Message>()
                .iter()
                .find(|m| m.has_to(email))
                .map(|m| m.subject().to_owned())
                .expect(email)
        };
        assert_eq!(
            subject("de@example.com"),
            "Order 1042",
            "no German: the default language"
        );
        assert_eq!(
            subject("uk-UA@example.com"),
            "Замовлення 1042",
            "the language without its region"
        );
        assert_eq!(subject("EN@example.com"), "Order 1042");
        assert_eq!(subject("none@example.com"), "Order 1042");
        Ok(())
    })
    .await
}

async fn queues_one_job_per_recipient(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = configure(connection)
        .with_config(|config, _| config.section_mut::<TemplateEngineConfig>().queue = Some("mail".into()))
        .create();
    app.command("migrate").await.assert_successful();
    app.scope(async || {
        let mut input = confirmation();
        if let Settings::Mail(mail) = &mut input.settings {
            mail.to = vec!["customer".into(), "manager".into(), "boss@example.com".into()];
        }
        templates::create(input).await?;

        let queue = laravel::queue::fake();
        let mut order = OrderPlaced::example();
        order.manager = Some(Recipient::new("manager@example.com"));
        assert_eq!(laravel_template_engine::send(order).await?, 3);
        queue.assert_pushed_times::<SendTemplateMail>(3);
        queue.assert_pushed_where::<SendTemplateMail>(|p| {
            p.queue() == "mail" && p.job().to.email == "manager@example.com"
        });

        // Without a manager, the optional recipient is skipped.
        assert_eq!(laravel_template_engine::send(OrderPlaced::example()).await?, 2);
        Ok(())
    })
    .await
}

async fn attaches_documents_and_files(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = app(connection).await?;
    app.scope(async || {
        let invoice = templates::create(invoice()).await?;
        let mut input = confirmation();
        if let Settings::Mail(mail) = &mut input.settings {
            mail.attach_documents = vec![invoice.id];
        }
        templates::create(input).await?;

        let mail = laravel::mail::fake();
        laravel_template_engine::mail(OrderPlaced::example())
            .attach(MailAttachment::bytes(b"terms".to_vec(), "terms.txt"))
            .send()
            .await?;
        let sent = mail.sent::<Message>();
        let names: Vec<&str> = sent[0]
            .attachments()
            .iter()
            .map(laravel::mail::Attachment::file_name)
            .collect();
        assert_eq!(names, vec!["invoice-1042.html", "terms.txt"]);
        Ok(())
    })
    .await
}

async fn dispatches_events(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = app(connection).await?;
    app.scope(async || {
        let created = templates::create(confirmation()).await?;
        // Valid when saved, but the currency comes from the data and isn't one.
        let mut broken = accounting();
        broken.content.get_mut("en").unwrap().body = "{{ order.total | money(order.number) }}".into();
        let broken = templates::create(broken).await?;

        let mail = laravel::mail::fake();
        let events = laravel::event::fake();
        assert_eq!(laravel_template_engine::send(OrderPlaced::example()).await?, 2);

        events.assert_dispatched_where::<TemplateRendered>(|e| e.template_id == created.id && e.locale == "uk");
        events.assert_dispatched_where::<TemplateMessageSent>(|e| {
            e.template_id == created.id
                && e.recipient == "olena@example.com"
                && e.locale == "uk"
                && e.kind == Kind::Mail
        });
        events.assert_dispatched_where::<TemplateMessageFailed>(|e| {
            e.template_id == broken.id && e.recipient == "accounting@example.com" && e.error.contains("currency")
        });
        assert_eq!(mail.sent::<Message>().len(), 1, "the broken template sends nothing");
        Ok(())
    })
    .await
}

async fn sends_tests_only_to_the_given_address(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = app(connection).await?;
    app.scope(async || {
        let template = templates::create(confirmation()).await?;
        let mail = laravel::mail::fake();
        templates::send_test(template.id, "me@example.com", Some("en")).await?;
        let sent = mail.sent::<Message>();
        assert_eq!(sent.len(), 1);
        assert!(sent[0].has_to("me@example.com"));
        assert!(
            sent[0].cc().is_empty() && sent[0].bcc().is_empty(),
            "the template's copies are left out"
        );
        assert_eq!(sent[0].subject(), "[Test] Order 1042");
        Ok(())
    })
    .await
}

async fn saving_checks_and_dispatches_model_events(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = app(connection).await?;
    app.scope(async || {
        let events = laravel::event::fake();
        let error = templates::create(confirmation().content("en", "x", "{{ nope }}"))
            .await
            .unwrap_err();
        let issues = error
            .downcast_ref::<TemplateError>()
            .expect("a template error")
            .issues();
        assert_eq!(issues[0].code, "unknown_variable");
        assert_eq!(Template::query().count().await?, 0);

        let template = templates::create(confirmation()).await?;
        events.assert_dispatched::<Created<Template>>();

        let mut input = template.to_input()?;
        input.name = "Renamed".into();
        let template = templates::update(template, input).await?;
        events.assert_dispatched::<Updated<Template>>();
        let stored = Template::find(template.id).await?.expect("stored");
        assert_eq!(stored.name, "Renamed");
        assert_eq!(stored.typed_settings()?, confirmation().settings);
        Ok(())
    })
    .await
}

async fn install_defaults_keeps_changes(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = app(connection).await?;
    app.command("template-engine:install-defaults")
        .await
        .assert_successful();
    app.scope(async || {
        let all = Template::query().get().await?;
        assert_eq!(all.len(), 2);
        let invoice = all.iter().find(|t| t.name == "Invoice").expect("the invoice");
        let confirmation = all.iter().find(|t| t.name == "Confirmation").expect("the confirmation");
        let Settings::Mail(mail) = confirmation.typed_settings()? else {
            panic!("an email")
        };
        assert_eq!(mail.attach_documents, vec![invoice.id]);

        let mut input = confirmation.to_input()?;
        input.content.get_mut("en").unwrap().subject = "Changed by a manager".into();
        templates::update(confirmation.clone(), input).await?;
        Ok::<_, laravel::Error>(())
    })
    .await?;

    app.command("template-engine:install-defaults")
        .await
        .assert_successful();
    app.scope(async || {
        assert_eq!(Template::query().count().await?, 2);
        let confirmation = Template::query()
            .filter(Template::name.eq("Confirmation"))
            .first()
            .await?
            .unwrap();
        assert_eq!(confirmation.content.0["en"].subject, "Changed by a manager");
        Ok(())
    })
    .await
}

async fn headers_and_one_chosen_template(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = app(connection).await?;
    app.scope(async || {
        templates::create(confirmation()).await?;
        let mut newsletter = confirmation();
        newsletter.name = "Newsletter".into();
        newsletter.is_active = false;
        let newsletter = templates::create(newsletter).await?;

        let mail = laravel::mail::fake();
        let queued = laravel_template_engine::mail(OrderPlaced::example())
            .template(newsletter.id)
            .header("List-Unsubscribe", "<https://example.com/unsubscribe/1>")
            .header("List-Unsubscribe-Post", "List-Unsubscribe=One-Click")
            .send()
            .await?;
        assert_eq!(queued, 1, "only the chosen template, though it is inactive");
        let sent = mail.sent::<Message>();
        assert_eq!(sent.len(), 1);
        let header = |name: &str| {
            sent[0]
                .headers()
                .iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.clone())
        };
        assert_eq!(
            header("List-Unsubscribe").as_deref(),
            Some("<https://example.com/unsubscribe/1>")
        );
        assert_eq!(
            header("List-Unsubscribe-Post").as_deref(),
            Some("List-Unsubscribe=One-Click")
        );

        let other = templates::create(invoice()).await?;
        let queued = laravel_template_engine::mail(OrderPlaced::example())
            .template(other.id)
            .send()
            .await?;
        assert_eq!(queued, 0, "a document template isn't an email");

        Ok(())
    })
    .await
}

on_each_database! {
    sends_every_active_template_to_its_recipients => "template_engine_send",
    falls_back_to_the_default_language => "template_engine_locale",
    queues_one_job_per_recipient => "template_engine_queue",
    attaches_documents_and_files => "template_engine_attach",
    dispatches_events => "template_engine_events",
    sends_tests_only_to_the_given_address => "template_engine_test_send",
    saving_checks_and_dispatches_model_events => "template_engine_save",
    install_defaults_keeps_changes => "template_engine_defaults",
    headers_and_one_chosen_template => "template_engine_headers",
}
