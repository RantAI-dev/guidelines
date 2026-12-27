//! Attacks every endpoint of the API description, so a new feature is tried the day it exists: without a
//! token, from another tenant, with an id nobody has, with bodies that do not fit, and with more rows
//! than one. It knows nothing about what a feature does.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "test code outside a #[test] function"
)]

use std::cell::Cell;
use std::collections::BTreeMap;

use platform::testing::{TestApp, TestResponse, TestUser};
use serde_json::{Value, json};
use sqlx::PgPool;
use tracing_subscriber::layer::{Context, SubscriberExt as _};

const NOBODY: &str = "00000000-0000-7000-8000-000000000000";

struct Operation {
    method: String,
    path: String,
    body: Option<Value>,
}

struct Api {
    description: Value,
    operations: Vec<Operation>,
}

impl Api {
    fn read() -> Self {
        let (_, openapi) = features::router().split_for_parts();
        let description = serde_json::to_value(openapi).unwrap();
        let mut operations = Vec::new();
        for (path, methods) in description["paths"].as_object().unwrap() {
            for (method, operation) in methods.as_object().unwrap() {
                let body = operation.pointer("/requestBody/content/application~1json/schema");
                operations.push(Operation {
                    method: method.to_uppercase(),
                    path: path.clone(),
                    body: body.cloned(),
                });
            }
        }
        Self {
            description,
            operations,
        }
    }

    /// The operations on one record: `/v1/projects/{id}`, `/v1/projects/{id}/archive`.
    fn on_a_record(&self) -> impl Iterator<Item = &Operation> {
        self.operations.iter().filter(|one| one.path.contains('{'))
    }

    /// The operations that make a record: a POST on a collection.
    fn creating(&self) -> impl Iterator<Item = &Operation> {
        self.operations
            .iter()
            .filter(|one| one.method == "POST" && !one.path.contains('{') && one.body.is_some())
    }

    fn resolve<'a>(&'a self, schema: &'a Value) -> &'a Value {
        if let Some(name) = schema["$ref"].as_str() {
            return self.resolve(self.description.pointer(&name[1..]).unwrap());
        }
        let choices = schema["oneOf"]
            .as_array()
            .or_else(|| schema["anyOf"].as_array());
        match choices.and_then(|all| all.iter().find(|one| one["type"] != "null")) {
            Some(choice) => self.resolve(choice),
            None => schema,
        }
    }

    /// A value that fits the schema. `number` makes two of them different; `made` has the records that
    /// a field like `projectId` can name.
    fn sample(&self, field: &str, schema: &Value, number: usize, made: &Made) -> Value {
        let schema = self.resolve(schema);
        if let Some(value) = schema.get("example").or_else(|| schema["enum"].get(0)) {
            return value.clone();
        }
        let types = schema["type"].to_string();
        if types.contains("object") {
            let fields = schema["properties"].as_object().into_iter().flatten();
            return fields
                .map(|(name, field)| (name.clone(), self.sample(name, field, number, made)))
                .collect();
        }
        if types.contains("string") {
            return json!(match schema["format"].as_str() {
                Some("date") => "2099-01-01".to_owned(),
                Some("date-time") => "2099-01-01T00:00:00.000Z".to_owned(),
                Some("uuid") => made.id_for(field),
                _ => {
                    let length = schema["minLength"].as_u64().unwrap_or(1).max(3);
                    let length = usize::try_from(length).unwrap();
                    format!("{number:a>length$}")
                }
            });
        }
        match () {
            () if types.contains("array") => json!([]),
            () if types.contains("boolean") => json!(false),
            () => schema.get("minimum").cloned().unwrap_or(json!(1)),
        }
    }
}

/// One record of the first tenant for each collection: `/v1/projects` and its id.
#[derive(Default)]
struct Made(BTreeMap<String, String>);

impl Made {
    fn id_for(&self, field: &str) -> String {
        let name = field.trim_end_matches("Id").to_lowercase();
        let found = self.0.iter().find(|(path, _)| {
            let collection = path.rsplit('/').next().unwrap().replace('-', "");
            !name.is_empty() && collection.starts_with(name.trim_end_matches('y'))
        });
        found.map_or_else(|| NOBODY.to_owned(), |(_, id)| id.clone())
    }

    fn path_of(&self, operation: &Operation) -> Option<String> {
        let (collection, rest) = operation.path.split_once("/{")?;
        let (_, action) = rest.split_once('}')?;
        let id = self.0.get(collection)?;
        Some(format!("{collection}/{id}{action}"))
    }
}

/// Makes a record in every collection. One that refers to another waits for it in the next round.
async fn make_all(api: &Api, admin: &TestUser, problems: &mut Vec<String>) -> Made {
    let mut made = Made::default();
    let mut refused = BTreeMap::new();
    for _ in api.creating() {
        for operation in api.creating() {
            if made.0.contains_key(&operation.path) {
                continue;
            }
            let body = api.sample("", operation.body.as_ref().unwrap(), 1, &made);
            let answer = admin.send("POST", &operation.path, Some(body)).await;
            if answer.status.is_success() && answer.body["id"].is_string() {
                refused.remove(&operation.path);
                made.0
                    .insert(operation.path.clone(), answer.id().to_owned());
            } else {
                refused.insert(operation.path.clone(), answer.body.to_string());
            }
        }
    }
    problems.extend(refused.iter().map(|(path, why)| {
        format!("POST {path}: the sweep cannot make a record, so nothing about it is tried. Give the refused field an example that is valid: #[schema(example = \"…\")]. It said: {why}")
    }));
    made
}

#[sqlx::test(migrations = "../../migrations")]
async fn nobody_gets_in_without_a_token_or_from_another_tenant(db: PgPool) {
    let api = Api::read();
    let app = TestApp::new(db, features::router());
    let (admin, other, stranger) = (app.admin().await, app.admin().await, app.stranger());
    let mut problems = Vec::new();
    let made = make_all(&api, &admin, &mut problems).await;

    for operation in &api.operations {
        let Operation { method, path, .. } = operation;
        let at = path.replace("{id}", NOBODY);
        let answer = stranger
            .send(method, &at, body(&api, operation, &made))
            .await;
        if answer.status != 401 {
            problems.push(format!("{method} {path} answers {} to a caller without a token. It must be 401: take `caller: Caller`.", answer.status));
        }
    }
    for operation in api.on_a_record() {
        let Operation { method, path, .. } = operation;
        let unknown = path.replace("{id}", NOBODY);
        let theirs = made.path_of(operation).unwrap_or_else(|| unknown.clone());
        for (at, whose) in [(unknown, "no"), (theirs, "another tenant's")] {
            let answer = other.send(method, &at, body(&api, operation, &made)).await;
            if answer.status != 404 {
                problems.push(format!("{method} {path} answers {} for {whose} record. It must be 404, or a caller learns or changes what is not theirs.", answer.status));
            }
        }
    }
    for (path, id) in &made.0 {
        if other.get(path).await.body.to_string().contains(id.as_str()) {
            problems.push(format!("GET {path} shows a record of another tenant."));
        }
    }
    report(&problems);
}

fn body(api: &Api, operation: &Operation, made: &Made) -> Option<Value> {
    let schema = operation.body.as_ref()?;
    Some(api.sample("", schema, 2, made))
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_body_that_does_not_fit_is_refused(db: PgPool) {
    let api = Api::read();
    let app = TestApp::new(db, features::router());
    let admin = app.admin().await;
    let mut problems = Vec::new();
    let made = make_all(&api, &admin, &mut problems).await;

    for operation in api.operations.iter().filter(|one| one.body.is_some()) {
        let Operation { method, path, .. } = operation;
        let at = made.path_of(operation).unwrap_or_else(|| path.clone());
        let good = body(&api, operation, &made).unwrap();
        let schema = api.resolve(operation.body.as_ref().unwrap());
        for field in schema["required"].as_array().into_iter().flatten() {
            let field = field.as_str().unwrap();
            let mut without = good.clone();
            without.as_object_mut().unwrap().remove(field);
            let status = admin.send(method, &at, Some(without)).await.status;
            if status != 400 {
                problems.push(format!("{method} {path} without {field} answers {status}. The description says it is required, so it must be 400. A field that may be null is Nullable, not Option."));
            }
        }
        for field in good.as_object().into_iter().flatten().map(|(name, _)| name) {
            for (bad, what) in misfits() {
                let mut with = good.clone();
                with[field] = bad;
                let status = admin.send(method, &at, Some(with)).await.status;
                if status.is_server_error() {
                    problems.push(format!("{method} {path} with {what} in {field} answers {status}. Check the field in types.rs, so it is a 400."));
                }
            }
        }
    }
    report(&problems);
}

fn misfits() -> [(Value, &'static str); 6] {
    [
        (json!({}), "an object"),
        (json!("a\u{0}b"), "a NUL character"),
        (json!("x".repeat(100_000)), "100,000 characters"),
        (json!(i64::MAX), "the largest number"),
        (json!(-1), "a negative number"),
        (json!("' OR 1=1 --"), "a piece of SQL"),
    ]
}

thread_local! {
    /// The statements sent by this thread. A test runs on one thread, so tests side by side do not mix.
    static SENT: Cell<usize> = const { Cell::new(0) };
}

struct Statements;

impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for Statements {
    fn on_event(&self, event: &tracing::Event<'_>, _: Context<'_, S>) {
        if event.metadata().target() == "sqlx::query" {
            SENT.set(SENT.get() + 1);
        }
    }
}

/// What a GET answers, and how many statements it took.
async fn counted(user: &TestUser, path: &str) -> (TestResponse, usize) {
    SENT.set(0);
    let answer = user.get(path).await;
    (answer, SENT.get())
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_list_is_paged_and_costs_the_same_for_more_rows(db: PgPool) {
    // One subscriber for the whole process: one per thread misses events while others start.
    let everyone = tracing_subscriber::registry().with(Statements);
    tracing::subscriber::set_global_default(everyone).unwrap();
    let api = Api::read();
    let app = TestApp::new(db, features::router());
    let admin = app.admin().await;
    let mut problems = Vec::new();
    let made = make_all(&api, &admin, &mut problems).await;

    for operation in api.creating().filter(|one| made.0.contains_key(&one.path)) {
        let path = &operation.path;
        if !api
            .operations
            .iter()
            .any(|one| one.method == "GET" && one.path == *path)
        {
            continue;
        }
        let (one_row, for_one) = counted(&admin, path).await;
        for number in 2..5 {
            let body = api.sample("", operation.body.as_ref().unwrap(), number, &made);
            admin.post(path, body).await;
        }
        let (rows, for_more) = counted(&admin, path).await;
        assert!(
            for_one > 0,
            "the sweep counts no statements, so it proves nothing"
        );
        if for_more > for_one {
            problems.push(format!("GET {path} sends {for_one} statements for one row and {for_more} for more. Read what the rows need in one query, with a JOIN or `= ANY($1)`."));
        }
        let first = admin.get(&format!("{path}?limit=1")).await;
        let is_paged = first.body["data"]
            .as_array()
            .is_some_and(|data| data.len() == 1);
        let has_more = rows.body["data"]
            .as_array()
            .is_some_and(|data| data.len() > 1);
        if one_row.status != 200 || !is_paged || has_more && first.body["nextCursor"].is_null() {
            problems.push(format!("GET {path} is not paged. Take PageQuery and return Page, or it reads every row a tenant ever made."));
        }
    }
    report(&problems);
}

fn report(problems: &[String]) {
    assert!(problems.is_empty(), "\n{}\n", problems.join("\n"));
}
