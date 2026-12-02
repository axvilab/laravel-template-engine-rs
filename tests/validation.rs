mod support;

use laravel_template_engine::{Issue, Settings, TemplateInput, templates};
use support::{confirmation, sqlite_app};

/// The issues of `input`, checked in a test application.
async fn issues(input: TemplateInput) -> Vec<Issue> {
    let app = sqlite_app().await.expect("the application starts");
    app.scope(async move || templates::check(&input).await)
        .await
        .expect("the check runs")
}

/// `input` with the English body replaced by `body`.
fn with_body(body: &str) -> TemplateInput {
    confirmation().content("en", "Order {{ order.number }}", body)
}

async fn only_issue(input: TemplateInput) -> Issue {
    let mut found = issues(input).await;
    assert_eq!(found.len(), 1, "expected one issue, got {found:#?}");
    found.remove(0)
}

#[tokio::test]
async fn a_valid_template_has_no_issues() {
    let body = r#"<p>{{ customer.name | upper }}</p>
{% if order.delivery == "courier" %}Courier{% else %}Pickup{% endif %}
{% for item in order.items %}{{ loop.index }}. {{ item.name }} × {{ item.quantity }} = {{ (item.price * item.quantity) | money("UAH") }}{% endfor %}
{{ order.placed_at | date("%d.%m.%Y") }} {{ order.note | default("—") }} {{ order.items | length }}
{% if manager %}{{ manager.email }}{% endif %} {{ order.number | sku }}
{% set total = order.total %}{{ total | number(2) }} {{ order.items | length | plural("item", "items") }}"#;
    assert_eq!(issues(with_body(body)).await, vec![]);
}

#[tokio::test]
async fn syntax_errors_have_a_line_and_a_column() {
    let issue = only_issue(with_body("<p>Hello</p>\n<p>{{ customer.name </p>")).await;
    assert_eq!(issue.code, "syntax");
    assert_eq!(issue.field, "content.en.body");
    assert_eq!(issue.line, Some(2));
    assert!(issue.column.is_some());
}

#[tokio::test]
async fn unknown_variables_suggest_the_closest_one() {
    let issue = only_issue(with_body("{{ order.numbr }}")).await;
    assert_eq!(issue.code, "unknown_variable");
    assert_eq!(issue.suggestion.as_deref(), Some("order.number"));
    assert!(
        issue.message.contains("Did you mean `order.number`?"),
        "{}",
        issue.message
    );
    assert_eq!(issue.line, Some(1));

    let issue = only_issue(with_body("{{ custmer.name }}")).await;
    assert_eq!(issue.suggestion.as_deref(), Some("customer"));

    let issue = only_issue(with_body("{% for item in order.items %}{{ item.nmae }}{% endfor %}")).await;
    assert_eq!(issue.suggestion.as_deref(), Some("item.name"));
}

#[tokio::test]
async fn loop_variables_only_exist_inside_the_loop() {
    let issue = only_issue(with_body("{% for item in order.items %}{% endfor %}{{ item.name }}")).await;
    assert_eq!(issue.code, "unknown_variable");
}

#[tokio::test]
async fn attributes_of_lists_and_text_are_explained() {
    let issue = only_issue(with_body("{{ order.items.name }}")).await;
    assert!(issue.message.contains("is a list"), "{}", issue.message);
    let issue = only_issue(with_body("{{ order.number.digits }}")).await;
    assert!(issue.message.contains("is a text"), "{}", issue.message);
}

#[tokio::test]
async fn for_only_goes_over_lists() {
    let issue = only_issue(with_body("{% for x in order %}{{ x }}{% endfor %}")).await;
    assert_eq!(issue.code, "not_a_list");
    assert_eq!(issue.suggestion.as_deref(), Some("order.items"));
    let issue = only_issue(with_body("{% for x in order.total %}{{ x }}{% endfor %}")).await;
    assert_eq!(issue.code, "not_a_list");
}

#[tokio::test]
async fn filters_must_exist() {
    let issue = only_issue(with_body("{{ order.total | mony }}")).await;
    assert_eq!(issue.code, "unknown_filter");
    assert_eq!(issue.suggestion.as_deref(), Some("money"));
    // Standard MiniJinja filters outside the list are unknown too.
    assert_eq!(
        only_issue(with_body("{{ order.number | safe }}")).await.code,
        "unknown_filter"
    );
    assert_eq!(
        only_issue(with_body("{{ order | tojson }}")).await.code,
        "unknown_filter"
    );
}

#[tokio::test]
async fn filters_get_the_right_arguments() {
    let issue = only_issue(with_body("{{ order.number | upper(2) }}")).await;
    assert_eq!(issue.code, "filter_arguments");
    let issue = only_issue(with_body("{{ order.number | replace(\"a\") }}")).await;
    assert_eq!(issue.code, "filter_arguments");
    let issue = only_issue(with_body("{{ order.total | number(\"two\") }}")).await;
    assert_eq!(issue.code, "filter_arguments");
    let issue = only_issue(with_body("{{ order.placed_at | date(\"%Q\") }}")).await;
    assert_eq!(issue.code, "filter_arguments");
    let issue = only_issue(with_body("{{ order.total | money(\"hryvnia\") }}")).await;
    assert_eq!(issue.code, "filter_arguments");
}

#[tokio::test]
async fn filters_get_the_right_input() {
    let issue = only_issue(with_body("{{ order.number | money }}")).await;
    assert_eq!(issue.code, "filter_input");
    let issue = only_issue(with_body("{{ order.total | date }}")).await;
    assert_eq!(issue.code, "filter_input");
}

#[tokio::test]
async fn plural_needs_a_form_for_each_category_of_the_language() {
    let input = confirmation().content(
        "uk",
        "Замовлення",
        "{{ order.items | length | plural(\"товар\", \"товари\") }}",
    );
    let issue = only_issue(input).await;
    assert_eq!(issue.code, "plural_forms");
    assert_eq!(issue.field, "content.uk.body");
    assert!(issue.message.contains("one, few, many"), "{}", issue.message);

    let input = confirmation().content(
        "pl",
        "Zamówienie",
        "{{ order.items | length | plural(\"produkt\", \"produkty\") }}",
    );
    assert_eq!(only_issue(input).await.code, "plural_forms");

    assert_eq!(
        issues(with_body("{{ order.items | length | plural(\"item\", \"items\") }}")).await,
        vec![]
    );
}

#[tokio::test]
async fn templates_cannot_call_code_or_load_other_templates() {
    assert_eq!(
        only_issue(with_body("{{ order.number.upper() }}")).await.code,
        "forbidden_call"
    );
    assert_eq!(only_issue(with_body("{{ customer() }}")).await.code, "forbidden_call");
    assert_eq!(
        only_issue(with_body(
            "{% autoescape false %}{{ customer.name }}{% endautoescape %}"
        ))
        .await
        .code,
        "forbidden_tag"
    );
    assert_eq!(
        only_issue(with_body("{% for i in [1] recursive %}{% endfor %}"))
            .await
            .code,
        "forbidden_tag"
    );
    for tag in [
        "{% include \"secret.html\" %}",
        "{% import \"x\" as y %}",
        "{% extends \"base\" %}",
        "{% macro m() %}{% endmacro %}",
    ] {
        assert_eq!(only_issue(with_body(tag)).await.code, "syntax", "{tag}");
    }
}

#[tokio::test]
async fn tests_must_exist() {
    let issue = only_issue(with_body("{% if order.note is definedd %}x{% endif %}")).await;
    assert_eq!(issue.code, "unknown_test");
    assert_eq!(issue.suggestion.as_deref(), Some("defined"));
}

#[tokio::test]
async fn nesting_is_limited() {
    let body = format!("{}x{}", "{% if order %}".repeat(11), "{% endif %}".repeat(11));
    assert_eq!(only_issue(with_body(&body)).await.code, "too_deep");
}

#[tokio::test]
async fn long_texts_are_rejected() {
    let body = "x".repeat(200_001);
    assert_eq!(only_issue(with_body(&body)).await.code, "too_long");
}

#[tokio::test]
async fn the_subject_is_checked_too() {
    let input = confirmation().content("en", "Order {{ order.nubmer }}", "<p>Hi</p>");
    let issue = only_issue(input).await;
    assert_eq!(issue.field, "content.en.subject");
    let input = confirmation().content("en", "", "<p>Hi</p>");
    assert_eq!(only_issue(input).await.code, "required");
}

#[tokio::test]
async fn recipients_are_recipient_variables_or_addresses() {
    let mut input = confirmation();
    if let Settings::Mail(mail) = &mut input.settings {
        mail.to = vec!["custome".into(), "not-an-address@".into()];
        mail.bcc = vec!["order".into()];
        mail.from = Some("Shop <shop@>".into());
    }
    let found = issues(input).await;
    let codes: Vec<(&str, &str)> = found.iter().map(|i| (i.field.as_str(), i.code)).collect();
    assert_eq!(
        codes,
        vec![
            ("settings.to.0", "unknown_recipient"),
            ("settings.to.1", "invalid_address"),
            ("settings.bcc.0", "unknown_recipient"),
            ("settings.from", "invalid_address"),
        ]
    );
    assert_eq!(found[0].suggestion.as_deref(), Some("customer"));
}

#[tokio::test]
async fn an_email_needs_someone_to_go_to() {
    let mut input = confirmation();
    if let Settings::Mail(mail) = &mut input.settings {
        mail.to.clear();
    }
    let issue = only_issue(input).await;
    assert_eq!((issue.field.as_str(), issue.code), ("settings.to", "required"));
}

#[tokio::test]
async fn attached_documents_must_exist() {
    let mut input = confirmation();
    if let Settings::Mail(mail) = &mut input.settings {
        mail.attach_documents = vec![99];
    }
    let issue = only_issue(input).await;
    assert_eq!(
        (issue.field.as_str(), issue.code),
        ("settings.attach_documents.0", "unknown_document")
    );
}

#[tokio::test]
async fn document_settings_are_checked() {
    let mut input = TemplateInput::document("order.placed", "Invoice").content("en", "", "<h1>{{ order.number }}</h1>");
    if let Settings::Document(document) = &mut input.settings {
        document.paper = "a44".into();
        document.filename = "invoice-{{ order.nr }}".into();
        document.format = laravel_template_engine::DocumentFormat::Html;
    }
    let found = issues(input).await;
    let codes: Vec<(&str, &str)> = found.iter().map(|i| (i.field.as_str(), i.code)).collect();
    assert_eq!(
        codes,
        vec![
            ("settings.paper", "invalid_paper"),
            ("settings.filename", "unknown_variable")
        ]
    );
    assert_eq!(found[0].suggestion.as_deref(), Some("a4"));
}

#[tokio::test]
async fn languages_and_types_must_exist() {
    let input = confirmation().content("not a language", "x", "y");
    assert_eq!(only_issue(input).await.code, "unknown_locale");

    let mut input = confirmation();
    input.type_key = "order.placd".into();
    let issue = only_issue(input).await;
    assert_eq!(issue.code, "unknown_type");
    assert_eq!(issue.suggestion.as_deref(), Some("order.placed"));

    let mut input = confirmation();
    input.name = " ".into();
    assert_eq!(only_issue(input).await.code, "required");
}
