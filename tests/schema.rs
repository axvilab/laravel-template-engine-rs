mod support;

use laravel_template_engine::{Node, find_type, type_of, types};
use support::{OrderPlaced, sqlite_app};

#[test]
fn derived_types_are_found_without_registration() {
    let keys: Vec<&str> = types().iter().map(|t| t.key).collect();
    assert_eq!(keys, vec!["order.placed", "report.daily"]);
    let info = find_type("order.placed").expect("registered by the derive");
    assert_eq!(info.description, "An order was placed");
    assert_eq!(info.recipients(), vec!["customer", "manager"]);
    assert_eq!(
        info.variable("order.items"),
        Some(type_of::<OrderPlaced>().variable("order.items").unwrap())
    );
    assert!(matches!(info.variable("order.items"), Some(Node::List(_))));
    assert_eq!(info.variable("customer.locale").map(|n| n.type_name()), Some("text"));
    assert_eq!(info.variable("order.nope"), None);
}

#[test]
fn the_editor_json_describes_the_tree() {
    let json = find_type("order.placed").unwrap().to_json().unwrap();
    let order = &json["variables"][2];
    assert_eq!(order["path"], "order");
    assert_eq!(order["type"], "object");
    let items = order["fields"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["name"] == "items")
        .unwrap();
    assert_eq!(items["type"], "list");
    assert_eq!(items["description"], "The items");
    assert_eq!(items["item"]["fields"][0]["path"], "item.name");
    let note = order["fields"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["name"] == "note")
        .unwrap();
    assert_eq!(note["optional"], true);
    assert_eq!(json["example"]["order"]["number"], "1042");
    assert_eq!(json["recipients"], serde_json::json!(["customer", "manager"]));
}

#[tokio::test]
async fn the_editor_gets_filters_and_the_cheat_sheet() -> laravel::Result<()> {
    let app = sqlite_app().await?;
    let schema = app
        .scope(async || laravel_template_engine::editor::schema().await)
        .await?;
    let filters: Vec<&str> = schema["filters"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["name"].as_str().unwrap())
        .collect();
    assert!(filters.contains(&"money") && filters.contains(&"plural") && filters.contains(&"sku"));
    assert_eq!(schema["types"].as_array().unwrap().len(), 2);
    assert!(
        schema["cheat_sheet"]
            .as_str()
            .unwrap()
            .contains("{% for item in order.items %}")
    );
    Ok(())
}
