#![allow(dead_code, unused_macros, unused_imports)]

use laravel::config::database::ConnectionConfig;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use laravel_template_engine::{
    DefaultTemplate, Filter, Recipient, Template, TemplateData, TemplateEngineServiceProvider, TemplateInput, templates,
};
use serde::Serialize;

/// An order was placed: the type most tests use.
#[derive(Serialize, TemplateData)]
#[template(key = "order.placed", description = "An order was placed", example = OrderPlaced::example, defaults = OrderPlaced::defaults)]
pub struct OrderPlaced {
    #[template(description = "The customer")]
    pub customer: Recipient,
    #[template(description = "The manager on duty")]
    pub manager: Option<Recipient>,
    #[template(description = "The order")]
    pub order: Order,
}

#[derive(Serialize, TemplateData)]
pub struct Order {
    #[template(description = "Order number")]
    pub number: String,
    #[template(description = "Courier or pickup")]
    pub delivery: String,
    #[template(description = "Total")]
    pub total: f64,
    #[template(description = "When it was placed")]
    pub placed_at: laravel::time::Timestamp,
    #[template(description = "The items")]
    pub items: Vec<Item>,
    #[template(description = "A note from the customer")]
    pub note: Option<String>,
}

#[derive(Serialize, TemplateData)]
pub struct Item {
    #[template(description = "Product name")]
    pub name: String,
    #[template(description = "How many")]
    pub quantity: u32,
    #[template(description = "Price of one")]
    pub price: f64,
}

impl OrderPlaced {
    pub fn example() -> Self {
        Self {
            customer: Recipient::new("olena@example.com").name("Olena").locale("uk"),
            manager: None,
            order: Order {
                number: "1042".into(),
                delivery: "courier".into(),
                total: 1250.5,
                placed_at: "2026-12-03T10:15:00Z".parse().expect("a timestamp"),
                items: vec![
                    Item {
                        name: "Lamp".into(),
                        quantity: 2,
                        price: 500.0,
                    },
                    Item {
                        name: "Bulb <LED>".into(),
                        quantity: 5,
                        price: 50.1,
                    },
                ],
                note: None,
            },
        }
    }

    pub fn defaults() -> Vec<DefaultTemplate> {
        vec![
            DefaultTemplate::document("Invoice")
                .content("en", "", "<h1>Invoice {{ order.number }}</h1>")
                .filename("invoice-{{ order.number }}")
                .html(),
            DefaultTemplate::mail("Confirmation")
                .content(
                    "en",
                    "Order {{ order.number }}",
                    "<p>Thank you, {{ customer.name }}!</p>",
                )
                .to(["customer"])
                .attach_document("Invoice"),
        ]
    }
}

/// A type with no recipients, for documents.
#[derive(Serialize, TemplateData)]
#[template(key = "report.daily", example = DailyReport::example)]
pub struct DailyReport {
    pub title: String,
    pub count: i64,
}

impl DailyReport {
    pub fn example() -> Self {
        Self {
            title: "Daily".into(),
            count: 3,
        }
    }
}

/// The layout most layout tests use.
pub const BRAND_LAYOUT: &str =
    r#"<style>.brand { color: #00aa66 }</style><div class="brand">ACME</div>{{ content }}<p>lang={{ locale }}</p>"#;

/// A 1×1 PNG.
pub fn png() -> Vec<u8> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD
        .decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=")
        .expect("a PNG")
}

pub fn sku_filter() -> Filter {
    Filter::new("sku", "A product code", |value, _| {
        Ok(laravel_template_engine::Value::from(format!("SKU-{value}")))
    })
}

/// The test application, before its tables exist.
pub fn configure(connection: ConnectionConfig) -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_config(move |config, _| {
            config.database.default = "app".into();
            config.database.add_connection("app", connection);
        })
        .with_providers(|providers| {
            providers.add(
                TemplateEngineServiceProvider::new()
                    .filter(sku_filter())
                    .image("logo", png())
                    .layout("brand", BRAND_LAYOUT)
                    .channel("telegram", "Telegram"),
            );
        })
}

/// The test application with its table.
pub async fn app(connection: ConnectionConfig) -> laravel::Result<Application> {
    let app = configure(connection).create();
    app.command("migrate").await.assert_successful();
    Ok(app)
}

/// An application on SQLite in memory, for tests that don't depend on the database.
pub async fn sqlite_app() -> laravel::Result<Application> {
    let mut connection = ConnectionConfig::new("sqlite::memory:");
    connection.max_connections = 1;
    app(connection).await
}

/// The confirmation email of most tests: to the customer, a copy to accounting.
pub fn confirmation() -> TemplateInput {
    let mut input = TemplateInput::mail("order.placed", "Confirmation")
        .content(
            "en",
            "Order {{ order.number }}",
            "<style>p { color: red }</style><p>Thank you, {{ customer.name }}!</p>",
        )
        .content(
            "uk",
            "Замовлення {{ order.number }}",
            "<p>Дякуємо, {{ customer.name }}!</p>",
        );
    if let laravel_template_engine::Settings::Mail(mail) = &mut input.settings {
        mail.to = vec!["customer".into()];
        mail.cc = vec!["Accounting <accounting@example.com>".into()];
    }
    input
}

/// One test per scenario and database: SQLite in memory, and a fresh database named `$database`
/// on the PostgreSQL and MySQL servers that `TEMPLATE_ENGINE_TEST_POSTGRES_URL` and
/// `TEMPLATE_ENGINE_TEST_MYSQL_URL` name.
macro_rules! on_each_database {
    ($($scenario:ident => $database:literal,)*) => {
        mod sqlite {
            $(
                #[tokio::test]
                async fn $scenario() -> laravel::Result<()> {
                    let mut connection = ConnectionConfig::new("sqlite::memory:");
                    connection.max_connections = 1;
                    super::$scenario(connection).await
                }
            )*
            use laravel::config::database::ConnectionConfig;
        }

        #[cfg(feature = "postgres")]
        mod postgres {
            $(
                #[tokio::test]
                async fn $scenario() -> laravel::Result<()> {
                    let url = std::env::var("TEMPLATE_ENGINE_TEST_POSTGRES_URL")?;
                    let mut connection = crate::support::fresh_database(&url, $database).await?;
                    connection.max_connections = 8;
                    super::$scenario(connection).await
                }
            )*
        }

        #[cfg(feature = "mysql")]
        mod mysql {
            $(
                #[tokio::test]
                async fn $scenario() -> laravel::Result<()> {
                    let url = std::env::var("TEMPLATE_ENGINE_TEST_MYSQL_URL")?;
                    let mut connection = crate::support::fresh_database(&url, $database).await?;
                    connection.max_connections = 8;
                    super::$scenario(connection).await
                }
            )*
        }
    };
}

/// A connection to a new, empty database named `name` on the server that `url` points at.
#[cfg(any(feature = "postgres", feature = "mysql"))]
pub async fn fresh_database(url: &str, name: &str) -> laravel::Result<ConnectionConfig> {
    use laravel::config::database::Database;
    use laravel::db::DatabaseManager;
    use laravel::db::sqlx::AssertSqlSafe;

    let (server, _) = url.rsplit_once('/').expect("the URL names a database");
    let force = if url.starts_with("postgres") {
        " WITH (FORCE)"
    } else {
        ""
    };
    let connection = DatabaseManager::new(&Database::default(), "/tmp").connect(ConnectionConfig::new(url))?;
    for sql in [
        format!("DROP DATABASE IF EXISTS {name}{force}"),
        format!("CREATE DATABASE {name}"),
    ] {
        connection.query(AssertSqlSafe(sql)).statement().await?;
    }
    connection.close().await;
    Ok(ConnectionConfig::new(format!("{server}/{name}")))
}

pub(crate) use on_each_database;
