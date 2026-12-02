mod support;

use laravel::config::database::ConnectionConfig;
use laravel::notification;
use laravel::notification::{Receives, ReceivesSms};
use laravel::sms::PhoneNumber;
use laravel_template_engine::templates::{self, Preview};
use laravel_template_engine::{Issue, NotificationTexts, Settings, TemplateError, TemplateInput};
use support::{OrderPlaced, app, on_each_database, sqlite_app};

fn sms() -> TemplateInput {
    TemplateInput::notification("order.placed", "SMS", "sms")
        .content("en", "", "Order {{ order.number }}: {{ order.total | money(\"UAH\") }}")
        .content(
            "uk",
            "",
            "Замовлення {{ order.number }}: {{ order.total | money(\"UAH\") }}",
        )
}

fn telegram() -> TemplateInput {
    TemplateInput::notification("order.placed", "Telegram", "telegram").content(
        "en",
        "New order",
        "{{ customer.name }} ordered {{ order.items | length }} {{ order.items | length | plural(\"item\", \"items\") }}",
    )
}

async fn issues(input: TemplateInput) -> Vec<Issue> {
    let app = sqlite_app().await.expect("the application starts");
    app.scope(async move || templates::check(&input).await)
        .await
        .expect("the check runs")
}

/// A user of the application, who gets text messages and Telegram messages.
pub struct User {
    pub phone: String,
    pub chat_id: String,
    pub locale: Option<String>,
}

impl ReceivesSms for User {
    fn sms_number(&self) -> Option<PhoneNumber> {
        Some(PhoneNumber::new(&self.phone))
    }
}

/// A channel from some package; the template engine knows nothing about it.
#[derive(Clone, Copy)]
pub struct Telegram;

#[notification::channel(name = "telegram")]
impl Telegram {
    async fn send(_chat_id: String, _text: String) -> laravel::Result<()> {
        // A real channel would call Telegram's API here.
        tokio::task::yield_now().await;
        Ok(())
    }
}

impl Receives<Telegram> for User {
    fn route(&self) -> Option<String> {
        Some(self.chat_id.clone())
    }
}

/// The application's notification: the texts come from the templates.
pub struct OrderNotice {
    pub texts: NotificationTexts,
}

#[notification]
impl OrderNotice {
    fn sms(&self, user: &User) -> laravel::Result<String> {
        self.texts.text("sms", user.locale.as_deref())
    }

    #[via(Telegram)]
    fn telegram(&self, user: &User) -> laravel::Result<String> {
        let text = self
            .texts
            .render("telegram", user.locale.as_deref())?
            .expect("a telegram template");
        Ok(format!("*{}*\n{}", text.subject, text.body))
    }
}

async fn notifications_use_the_templates_on_any_channel(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = app(connection).await?;
    app.scope(async || {
        templates::create(sms()).await?;
        templates::create(telegram()).await?;
        let fake = notification::fake();

        let texts = laravel_template_engine::notification(&OrderPlaced::example()).await?;
        assert_eq!(texts.channels(), vec!["sms", "telegram"]);
        let user = User {
            phone: "+380501234567".into(),
            chat_id: "42".into(),
            locale: Some("uk".into()),
        };
        notification::to(&user).send(OrderNotice { texts }).await?;

        let sent = fake.sent::<OrderNotice>();
        assert_eq!(sent.len(), 1);
        assert_eq!(
            sent[0].sms().map(|sms| sms.text().replace('\u{a0}', " ")).as_deref(),
            Some("Замовлення 1042: 1 250,50 ₴"),
            "the user's language"
        );
        assert_eq!(
            sent[0].message::<Telegram>().map(String::as_str),
            Some("*New order*\nOlena ordered 2 items")
        );
        Ok(())
    })
    .await
}

async fn a_missing_channel_template_is_an_error(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = app(connection).await?;
    app.scope(async || {
        templates::create(sms()).await?;
        let texts = laravel_template_engine::notification(&OrderPlaced::example()).await?;
        assert_eq!(texts.render("telegram", None)?, None);
        let error = texts.text("telegram", None).unwrap_err();
        assert!(matches!(
            error.downcast_ref::<TemplateError>(),
            Some(TemplateError::NoNotification { .. })
        ));
        Ok(())
    })
    .await
}

async fn one_active_template_per_channel(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = app(connection).await?;
    app.scope(async || {
        let first = templates::create(sms()).await?;
        let mut second = sms();
        second.name = "Another SMS".into();
        let issues = templates::check(&second).await?;
        assert_eq!(
            issues.iter().map(|i| i.code).collect::<Vec<_>>(),
            vec!["duplicate_channel"]
        );

        second.is_active = false;
        assert_eq!(templates::check(&second).await?, vec![], "an inactive one is fine");
        assert_eq!(
            templates::check(&first.to_input()?).await?,
            vec![],
            "the template itself is fine"
        );
        Ok(())
    })
    .await
}

on_each_database! {
    notifications_use_the_templates_on_any_channel => "template_engine_notifications",
    a_missing_channel_template_is_an_error => "template_engine_missing_channel",
    one_active_template_per_channel => "template_engine_duplicate_channel",
}

#[tokio::test]
async fn channels_must_be_known() {
    let found = issues(TemplateInput::notification("order.placed", "x", "telegarm").content("en", "", "Hi")).await;
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].field.as_str(), found[0].code),
        ("settings.channel", "unknown_channel")
    );
    assert_eq!(found[0].suggestion.as_deref(), Some("telegram"));

    let found = issues(TemplateInput::notification("order.placed", "x", "").content("en", "", "Hi")).await;
    assert_eq!(found[0].code, "required");
}

#[tokio::test]
async fn notification_texts_are_checked_like_any_template() {
    let found = issues(TemplateInput::notification("order.placed", "x", "sms").content(
        "en",
        "{{ ordr }}",
        "{{ order.nubmer }}",
    ))
    .await;
    let codes: Vec<(&str, &str)> = found.iter().map(|i| (i.field.as_str(), i.code)).collect();
    assert_eq!(
        codes,
        vec![
            ("content.en.subject", "unknown_variable"),
            ("content.en.body", "unknown_variable")
        ]
    );
}

#[tokio::test]
async fn previews_render_the_text() -> laravel::Result<()> {
    let app = sqlite_app().await?;
    let input = telegram();
    let preview = app.scope(async || templates::preview(&input, Some("en")).await).await?;
    let Preview::Notification(text) = preview else {
        panic!("a notification")
    };
    assert_eq!(
        (text.subject.as_str(), text.body.as_str()),
        ("New order", "Olena ordered 2 items")
    );
    Ok(())
}

#[tokio::test]
async fn the_editor_lists_the_channels() -> laravel::Result<()> {
    let app = sqlite_app().await?;
    let schema = app
        .scope(async || laravel_template_engine::editor::schema().await)
        .await?;
    let names: Vec<&str> = schema["channels"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["sms", "slack", "telegram"]);
    Ok(())
}

#[allow(dead_code)]
fn _settings_are_notifications(input: &TemplateInput) -> bool {
    matches!(input.settings, Settings::Notification(_))
}
