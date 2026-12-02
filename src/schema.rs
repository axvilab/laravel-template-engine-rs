//! What a template type's variables look like: the tree the editor shows and the checks use.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::Arc;

use serde::Serialize;

use crate::Recipient;
use crate::defaults::DefaultTemplate;

/// The shape of a value a template can read.
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    /// Text.
    Text,
    /// A whole or decimal number.
    Number,
    /// `true` or `false`.
    Bool,
    /// A date or a date and time, given to templates as ISO 8601 text.
    Date,
    /// Someone a message can go to: `email`, `name` and `locale`.
    Recipient,
    /// A value that may be missing.
    Optional(Box<Node>),
    /// A list of values of one shape, for `{% for %}`.
    List(Box<Node>),
    /// Named fields.
    Object(Vec<Field>),
    /// Anything: the checks don't look inside.
    Any,
}

/// A named field of an object.
#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    /// The name templates use.
    pub name: &'static str,
    /// What the field holds, in words for the person editing the template.
    pub description: &'static str,
    /// The field's shape.
    pub node: Node,
}

impl Field {
    /// A field. The derive macro writes these.
    #[must_use]
    pub fn new(name: &'static str, description: &'static str, node: Node) -> Self {
        Self {
            name,
            description,
            node,
        }
    }
}

impl Node {
    /// The node without any [`Node::Optional`] around it.
    #[must_use]
    pub fn required(&self) -> &Node {
        match self {
            Node::Optional(inner) => inner.required(),
            other => other,
        }
    }

    /// The fields of an object, or of a recipient (`email`, `name`, `locale`).
    #[must_use]
    pub fn fields(&self) -> Option<Vec<Field>> {
        match self.required() {
            Node::Object(fields) => Some(fields.clone()),
            Node::Recipient => Some(recipient_fields()),
            _ => None,
        }
    }

    /// A short name of the shape, as the editor's JSON writes it.
    #[must_use]
    pub fn type_name(&self) -> &'static str {
        match self.required() {
            Node::Text => "text",
            Node::Number => "number",
            Node::Bool => "bool",
            Node::Date => "date",
            Node::Recipient => "recipient",
            Node::List(_) => "list",
            Node::Object(_) => "object",
            Node::Any | Node::Optional(_) => "any",
        }
    }
}

fn recipient_fields() -> Vec<Field> {
    vec![
        Field::new("email", "Email address", Node::Text),
        Field::new("name", "Name", Node::Optional(Box::new(Node::Text))),
        Field::new(
            "locale",
            "Preferred language, such as `uk` or `en`",
            Node::Optional(Box::new(Node::Text)),
        ),
    ]
}

/// A type that can describe its shape to the template engine. Derive it with
/// [`TemplateData`](crate::TemplateData) for your own structs.
pub trait Describe {
    /// The shape of the type's values.
    fn describe() -> Node;
}

macro_rules! describe_as {
    ($node:expr => $($ty:ty),* $(,)?) => {
        $(impl Describe for $ty {
            fn describe() -> Node {
                $node
            }
        })*
    };
}

describe_as!(Node::Text => String, str, char, std::borrow::Cow<'_, str>);
describe_as!(Node::Number => i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64);
describe_as!(Node::Bool => bool);
describe_as!(Node::Recipient => Recipient);
describe_as!(Node::Any => serde_json::Value);
describe_as!(Node::Date => laravel::time::Timestamp, laravel::time::ZonedDateTime, laravel::time::civil::Date,
    laravel::time::civil::DateTime, chrono::NaiveDate, chrono::NaiveDateTime);

impl<Tz: chrono::TimeZone> Describe for chrono::DateTime<Tz> {
    fn describe() -> Node {
        Node::Date
    }
}

impl<T: Describe + ?Sized> Describe for &T {
    fn describe() -> Node {
        T::describe()
    }
}

impl<T: Describe + ?Sized> Describe for Box<T> {
    fn describe() -> Node {
        T::describe()
    }
}

impl<T: Describe + ?Sized> Describe for Arc<T> {
    fn describe() -> Node {
        T::describe()
    }
}

impl<T: Describe> Describe for Option<T> {
    fn describe() -> Node {
        Node::Optional(Box::new(T::describe()))
    }
}

macro_rules! describe_list {
    ($($ty:ty),*) => {
        $(impl<T: Describe> Describe for $ty {
            fn describe() -> Node {
                Node::List(Box::new(T::describe()))
            }
        })*
    };
}

describe_list!(Vec<T>, [T], VecDeque<T>, BTreeSet<T>, HashSet<T>);

impl<T: Describe, const N: usize> Describe for [T; N] {
    fn describe() -> Node {
        Node::List(Box::new(T::describe()))
    }
}

impl<K, V: Describe> Describe for BTreeMap<K, V> {
    fn describe() -> Node {
        Node::Any
    }
}

impl<K, V: Describe, S> Describe for HashMap<K, V, S> {
    fn describe() -> Node {
        Node::Any
    }
}

/// A template type: what one kind of event, such as `order.placed`, gives its templates. Derive
/// it with [`TemplateData`](crate::TemplateData) and `#[template(key = "...", example = ...)]`;
/// the engine finds derived types on its own.
pub trait TemplateType: Describe + serde::Serialize + Send + Sync + 'static {
    /// The key templates of this type are stored under, such as `order.placed`.
    const KEY: &'static str;
    /// What the type is for, in words for the person editing its templates.
    const DESCRIPTION: &'static str;

    /// Data for previews and test sends.
    fn example() -> Self;

    /// Templates `template-engine:install-defaults` creates when the type has none of that name.
    fn defaults() -> Vec<DefaultTemplate>;
}

/// A template type as the engine sees it at run time.
#[derive(Debug, Clone)]
pub struct TypeInfo {
    /// The type's key.
    pub key: &'static str,
    /// What it's for.
    pub description: &'static str,
    /// Its variables.
    pub variables: Vec<Field>,
    pub(crate) example: fn() -> serde_json::Result<serde_json::Value>,
    pub(crate) defaults: fn() -> Vec<DefaultTemplate>,
}

impl TypeInfo {
    /// The example data, as templates see it.
    ///
    /// # Errors
    ///
    /// Fails when the example doesn't serialize.
    pub fn example(&self) -> laravel::Result<serde_json::Value> {
        (self.example)()
            .map_err(|e| laravel::Error::msg(format!("the example of `{}` doesn't serialize: {e}", self.key)))
    }

    /// The templates this type comes with.
    #[must_use]
    pub fn defaults(&self) -> Vec<DefaultTemplate> {
        (self.defaults)()
    }

    /// The paths of the variables a message can be sent to, such as `customer`: fields that hold a
    /// [`Recipient`], an optional one or a list of them, outside of other lists.
    #[must_use]
    pub fn recipients(&self) -> Vec<String> {
        let mut paths = Vec::new();
        collect_recipients(&self.variables, "", &mut paths);
        paths
    }

    /// The variable at `path`, such as `order.number`, if the type has it.
    #[must_use]
    pub fn variable(&self, path: &str) -> Option<Node> {
        let mut node = Node::Object(self.variables.clone());
        for part in path.split('.') {
            let fields = node.fields()?;
            node = fields.into_iter().find(|f| f.name == part)?.node;
        }
        Some(node)
    }

    /// The type as JSON for an editor: the variable tree with types, descriptions and paths, the
    /// recipient variables and the example data.
    ///
    /// # Errors
    ///
    /// Fails when the example doesn't serialize.
    pub fn to_json(&self) -> laravel::Result<serde_json::Value> {
        Ok(serde_json::json!({
            "key": self.key,
            "description": self.description,
            "variables": fields_json(&self.variables, ""),
            "recipients": self.recipients(),
            "example": self.example()?,
        }))
    }
}

fn collect_recipients(fields: &[Field], prefix: &str, paths: &mut Vec<String>) {
    for field in fields {
        let path = join(prefix, field.name);
        match field.node.required() {
            Node::Recipient => paths.push(path),
            Node::List(item) if *item.required() == Node::Recipient => paths.push(path),
            Node::Object(inner) => collect_recipients(inner, &path, paths),
            _ => {}
        }
    }
}

pub(crate) fn join(prefix: &str, name: &str) -> String {
    if prefix.is_empty() {
        name.to_owned()
    } else {
        format!("{prefix}.{name}")
    }
}

#[derive(Serialize)]
struct FieldJson {
    name: &'static str,
    path: String,
    #[serde(rename = "type")]
    kind: &'static str,
    description: &'static str,
    optional: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    item: Option<Box<NodeJson>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fields: Option<Vec<FieldJson>>,
}

#[derive(Serialize)]
struct NodeJson {
    #[serde(rename = "type")]
    kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    item: Option<Box<NodeJson>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fields: Option<Vec<FieldJson>>,
}

fn fields_json(fields: &[Field], prefix: &str) -> Vec<FieldJson> {
    fields
        .iter()
        .map(|field| {
            let path = join(prefix, field.name);
            let (item, fields) = children(&field.node, &path);
            FieldJson {
                name: field.name,
                kind: field.node.type_name(),
                description: field.description,
                optional: matches!(field.node, Node::Optional(_)),
                path,
                item,
                fields,
            }
        })
        .collect()
}

/// A list's items are reached through a loop variable, so their paths start again from `item`.
fn children(node: &Node, path: &str) -> (Option<Box<NodeJson>>, Option<Vec<FieldJson>>) {
    match node.required() {
        Node::List(item) => {
            let (inner_item, inner_fields) = children(item, "item");
            let json = NodeJson {
                kind: item.type_name(),
                item: inner_item,
                fields: inner_fields,
            };
            (Some(Box::new(json)), None)
        }
        other => (None, other.fields().map(|fields| fields_json(&fields, path))),
    }
}

#[doc(hidden)]
pub struct Registration {
    key: &'static str,
    description: &'static str,
    describe: fn() -> Node,
    example: fn() -> serde_json::Result<serde_json::Value>,
    defaults: fn() -> Vec<DefaultTemplate>,
}

impl Registration {
    #[must_use]
    pub const fn of<T: TemplateType>() -> Self {
        Self {
            key: T::KEY,
            description: T::DESCRIPTION,
            describe: T::describe,
            example: example_of::<T>,
            defaults: T::defaults,
        }
    }

    pub(crate) fn info(&self) -> TypeInfo {
        let variables = match (self.describe)() {
            Node::Object(fields) => fields,
            _ => Vec::new(),
        };
        TypeInfo {
            key: self.key,
            description: self.description,
            variables,
            example: self.example,
            defaults: self.defaults,
        }
    }
}

fn example_of<T: TemplateType>() -> serde_json::Result<serde_json::Value> {
    serde_json::to_value(T::example())
}

inventory::collect!(Registration);

/// Every template type in the application, sorted by key.
#[must_use]
pub fn types() -> Vec<TypeInfo> {
    let mut types: Vec<TypeInfo> = inventory::iter::<Registration>().map(Registration::info).collect();
    types.sort_by_key(|t| t.key);
    types.dedup_by_key(|t| t.key);
    types
}

/// The template type with `key`.
#[must_use]
pub fn find_type(key: &str) -> Option<TypeInfo> {
    inventory::iter::<Registration>()
        .find(|r| r.key == key)
        .map(Registration::info)
}

/// The template type `T`.
#[must_use]
pub fn type_of<T: TemplateType>() -> TypeInfo {
    Registration::of::<T>().info()
}
