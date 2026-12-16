//! The Rust code of the README and of the pages in `docs/` is code of this file, so a page can't
//! show what doesn't compile. `// …` on a page stands for what it leaves out.
#![cfg(feature = "pdf")]
#![allow(dead_code, clippy::missing_errors_doc, clippy::unused_async)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use laravel::config::database::ConnectionConfig;
use laravel::event::{Event, listener};
use laravel::foundation::ApplicationBuilder;
use laravel::model::Updated;
use laravel::notification;
use laravel::notification::ReceivesSms;
use laravel::prelude::Params;
use laravel::sms::PhoneNumber;
use laravel::testing::prelude::*;
use laravel_template_engine::events::TemplateMessageFailed;
use laravel_template_engine::templates::{self, Preview};
use laravel_template_engine::{
    DefaultTemplate, Filter, MailAttachment, MailSettings, NotificationTexts, Recipient, Settings, Template,
    TemplateData, TemplateEngineServiceProvider, TemplateError, TemplateInput, Value, editor,
};
use serde::Serialize;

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

impl OrderPlaced {
    fn example() -> Self {
        Self {
            customer: Recipient::new("olena@example.com").name("Olena").locale("uk"),
            order: Order {
                number: "1042".into(),
                total: 1250.5,
                placed_at: "2026-12-03T10:15:00Z".parse().expect("a moment"),
                items: vec![Item {
                    name: "Lamp".into(),
                    quantity: 2,
                }],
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
                .content(
                    "en",
                    "Order {{ order.number }}",
                    "<p>Thank you, {{ customer.name }}!</p>",
                )
                .content(
                    "uk",
                    "Замовлення {{ order.number }}",
                    "<p>Дякуємо, {{ customer.name }}!</p>",
                )
                .to(["customer"])
                .cc(["Accounting <accounting@example.com>"])
                .attach_document("Invoice"),
        ]
    }
}

#[derive(Serialize, TemplateData)]
#[template(key = "report.daily", example = DailyReport::example)]
pub struct DailyReport {
    #[template(description = "What the report is about")]
    pub title: String,
    pub count: i64,
}

impl DailyReport {
    fn example() -> Self {
        Self {
            title: "Daily".into(),
            count: 3,
        }
    }
}

/// The layout of `docs/guide/layouts.md`.
const BRAND: &str = r#"<style>
  .header { border-bottom: 2px solid #0a6; padding-bottom: 8px }
  .footer { color: #777; font-size: 12px }
</style>
<div class="header"><img src="logo" alt="Acme" style="width: 40mm"></div>
{{ content }}
<div class="footer">
  {% if locale == "uk" %}ТОВ «Акме», Київ{% else %}Acme Ltd., Kyiv{% endif %}
</div>
"#;

const LOGO: &[u8] = &[];
const INTER: &[u8] = &[];

fn install() -> ApplicationBuilder {
    Application::configure().with_providers(|providers| {
        providers.add(TemplateEngineServiceProvider::new());
    })
}

fn pictures() -> TemplateEngineServiceProvider {
    TemplateEngineServiceProvider::new()
        .image("logo", LOGO.to_vec())
        .font("Inter", INTER.to_vec())
}

fn layouts() -> TemplateEngineServiceProvider {
    TemplateEngineServiceProvider::new().layout("brand", BRAND)
}

fn channels() -> TemplateEngineServiceProvider {
    TemplateEngineServiceProvider::new().channel("telegram", "Telegram")
}

fn format_phone(phone: &str) -> String {
    phone.to_owned()
}

fn filters() -> TemplateEngineServiceProvider {
    TemplateEngineServiceProvider::new().filter(
        Filter::new(
            "phone",
            "A phone number with spaces",
            |value: Value, _args: &[Value]| Ok(Value::from(format_phone(&value.to_string()))),
        )
        .example("{{ customer.phone | phone }}"),
    )
}

pub struct User {
    pub phone: String,
    pub locale: Option<String>,
}

impl ReceivesSms for User {
    fn sms_number(&self) -> Option<PhoneNumber> {
        Some(PhoneNumber::new(&self.phone))
    }
}

pub struct OrderShippedNotice {
    pub texts: NotificationTexts,
}

#[notification]
impl OrderShippedNotice {
    fn sms(&self, user: &User) -> laravel::Result<String> {
        self.texts.text("sms", user.locale.as_deref())
    }
}

async fn notifying(user: User, customer: Recipient, order: Order) -> laravel::Result<()> {
    let texts = laravel_template_engine::notification(&OrderPlaced { customer, order }).await?;
    notification::to(&user).queue(OrderShippedNotice { texts }).await?;
    Ok(())
}

async fn load_order(_id: i64) -> laravel::Result<OrderPlaced> {
    Ok(OrderPlaced::example())
}

pub async fn invoice(Params(id): Params<i64>) -> laravel::Result<laravel::http::Download> {
    let order = load_order(id).await?;
    let invoice = laravel_template_engine::document(&order)
        .named("Invoice")
        .locale("uk")
        .render()
        .await?;
    Ok(invoice.into_download())
}

async fn one_that_people_picked(issue: OrderPlaced, template_id: i64) -> laravel::Result<()> {
    laravel_template_engine::mail(issue)
        .template(template_id)
        .send()
        .await?;
    Ok(())
}

async fn files_and_headers(order: OrderPlaced, unsubscribe_url: &str) -> laravel::Result<()> {
    laravel_template_engine::mail(order)
        .attach(MailAttachment::storage("terms/2026.pdf"))
        .header("List-Unsubscribe", format!("<{unsubscribe_url}>"))
        .send()
        .await?;
    Ok(())
}

#[listener]
async fn log_failed(event: Event<TemplateMessageFailed>) -> laravel::Result<()> {
    eprintln!("{} didn't reach {}: {}", event.type_key, event.recipient, event.error);
    Ok(())
}

#[listener]
async fn audit(event: Event<Updated<Template>>) -> laravel::Result<()> {
    for change in &event.changes {
        println!("{}: {:?} -> {:?}", change.column, change.old, change.new);
    }
    Ok(())
}

fn input_without_mistakes() -> TemplateInput {
    TemplateInput::mail("order.placed", "Another").content("en", "Order {{ order.number }}", "<p>Thank you!</p>")
}

#[tokio::test]
async fn the_first_template() -> laravel::Result<()> {
    let mut connection = ConnectionConfig::new("sqlite::memory:");
    connection.max_connections = 1;
    let app = install()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_config(move |config, _| {
            config.database.default = "app".into();
            config.database.add_connection("app", connection);
        })
        .create();
    app.command("migrate").await.assert_successful();
    app.command("template-engine:install-defaults")
        .await
        .assert_successful();
    app.scope(async || {
        let templates = Template::query()
            .filter(Template::type_key.eq("order.placed"))
            .get()
            .await?;
        assert_eq!(templates.len(), 2);

        let customer = Recipient::new("olena@example.com").name("Olena").locale("uk");
        let OrderPlaced { order, .. } = OrderPlaced::example();
        laravel_template_engine::send(OrderPlaced { customer, order }).await?;

        let mut input = TemplateInput::mail("order.placed", "Confirmation").content(
            "en",
            "Order {{ order.numbr }}",
            "<p>Thank you!</p>",
        );
        input.settings = Settings::Mail(MailSettings {
            to: vec!["customer".into()],
            ..MailSettings::default()
        });
        let issues = templates::check(&input).await?;
        // As `docs/guide/saving.md` shows it.
        assert_eq!(
            issues[0].to_string(),
            "content.en.subject (line 1): There's no `order.numbr`. Did you mean `order.number`?"
        );

        if let Err(error) = templates::create(input).await
            && let Some(error) = error.downcast_ref::<TemplateError>()
        {
            for issue in error.issues() {
                println!("{issue}");
            }
        }

        let mut input = input_without_mistakes();
        input.settings = Settings::Mail(MailSettings {
            to: vec!["customer".into()],
            ..MailSettings::default()
        });
        match templates::preview(&input, Some("en")).await? {
            Preview::Mail(mail) => println!("{}", mail.html),
            Preview::Document(document) => println!("{}", document.html),
            _ => {}
        }

        let template = templates::create(input).await?;
        templates::send_test(template.id, "me@example.com", Some("uk")).await?;

        let schema = editor::schema().await?;
        assert!(schema["types"].as_array().is_some_and(|types| types.len() == 2));
        Ok(())
    })
    .await
}

#[test]
fn every_setting_is_on_its_page() {
    let names = |text: &str| -> BTreeSet<String> {
        text.split(|letter: char| !(letter.is_ascii_uppercase() || letter == '_'))
            .filter(|word| word.starts_with("TEMPLATE_ENGINE_"))
            .map(str::to_owned)
            .collect()
    };
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/reference/settings.md");

    assert_eq!(names(&read(&page)), names(include_str!("../src/config.rs")));
}

#[test]
fn the_code_of_the_pages_is_here() {
    let here = squeeze(include_str!("docs.rs"));
    let readme = Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md");
    let missing: Vec<_> = pages()
        .iter()
        .chain([&readme])
        .flat_map(|page| blocks(page, "rust").into_iter().map(move |block| (page, block)))
        .filter(|(_, block)| {
            let mut statements = block.split("// …").flat_map(|piece| piece.split(";\n"));
            statements.any(|statement| !here.contains(&squeeze(statement)))
        })
        .map(|(page, block)| format!("{}:\n{block}", page.display()))
        .collect();

    assert!(
        missing.is_empty(),
        "code that isn't in tests/docs.rs:\n\n{}",
        missing.join("\n\n")
    );
}

#[test]
fn links_lead_to_pages() {
    for page in pages() {
        let text = read(&page);
        for link in text
            .split("](")
            .skip(1)
            .filter_map(|rest| rest.split_once(')'))
            .map(|(link, _)| link)
        {
            let file = link.split('#').next().unwrap_or_default();
            if file.is_empty() || link.starts_with("http") {
                continue;
            }
            let target = page.with_file_name(file);
            assert!(target.exists(), "{} links to {link}", page.display());
        }
    }
}

fn pages() -> Vec<PathBuf> {
    let mut folders = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("docs")];
    let mut pages = Vec::new();
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).expect("a folder of docs") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|extension| extension == "md") {
                pages.push(path);
            }
        }
    }
    pages
}

fn read(page: &Path) -> String {
    fs::read_to_string(page).expect("a page")
}

fn blocks(page: &Path, language: &str) -> Vec<String> {
    read(page)
        .split(&format!("```{language}\n"))
        .skip(1)
        .filter_map(|rest| rest.split_once("```"))
        .map(|(block, _)| block.to_owned())
        .collect()
}

/// A page may break lines where this file doesn't, and rustfmt adds commas at their ends.
fn squeeze(code: &str) -> String {
    let code: String = code.split_whitespace().collect();
    code.replace(",)", ")").replace(",]", "]").replace(",}", "}")
}
