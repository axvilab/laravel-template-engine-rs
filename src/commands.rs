//! The package's console commands.

use laravel::console::{Console, command};
use laravel::db::Json;
use laravel::model::create;

use crate::defaults::DefaultTemplate;
use crate::schema::types;
use crate::template::{Settings, Template};

/// Create the templates the template types come with. Templates that already exist (by type
/// and name) are left as they are, so changes people made are kept.
#[command("template-engine:install-defaults")]
pub async fn install_defaults(console: &mut Console) -> laravel::Result<()> {
    let mut created = 0;
    for info in types() {
        let defaults = info.defaults();
        // Documents first, so emails can attach them by name.
        let (documents, emails): (Vec<DefaultTemplate>, Vec<DefaultTemplate>) = defaults
            .into_iter()
            .partition(|d| matches!(d.settings, Settings::Document(_)));
        for default in documents.into_iter().chain(emails) {
            if install(info.key, default, console).await? {
                created += 1;
            }
        }
    }
    console.success(format!("Created {created} template(s)."));
    Ok(())
}

async fn install(type_key: &str, default: DefaultTemplate, console: &mut Console) -> laravel::Result<bool> {
    let existing = Template::query()
        .filter(Template::type_key.eq(type_key) & Template::name.eq(default.name.as_str()))
        .first()
        .await?;
    if existing.is_some() {
        console.line(format!("Kept {type_key}: {}", default.name));
        return Ok(false);
    }

    let mut settings = default.settings;
    if let Settings::Mail(mail) = &mut settings {
        for name in &default.attach_documents {
            let document = Template::query()
                .filter(Template::type_key.eq(type_key) & Template::name.eq(name.as_str()))
                .first()
                .await?;
            match document {
                Some(document) => mail.attach_documents.push(document.id),
                None => console.warn(format!(
                    "{type_key}: {} attaches `{name}`, which doesn't exist.",
                    default.name
                )),
            }
        }
    }
    let kind = settings.kind();
    let settings = settings.to_json();
    let content = Json(default.content);
    let name = default.name;
    create!(Template {
        type_key: type_key.to_owned(),
        kind,
        name: name.clone(),
        is_active: true,
        content,
        settings,
        ..
    })
    .await?;
    console.info(format!("Created {type_key}: {name}"));
    Ok(true)
}
