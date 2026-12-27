//! What every feature folder looks like. Each message says how to fix what it found.

#![allow(clippy::unwrap_used, reason = "test code outside a #[test] function")]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const FILES: [&str; 5] = ["mod.rs", "types.rs", "store.rs", "routes.rs", "tests.rs"];

struct Source {
    feature: String,
    /// The name in the feature's folder: `store.rs`, `store/report.rs`.
    file: String,
    text: String,
}

/// Read when the test runs, not when it is built: checkouts may share one build folder.
fn root() -> PathBuf {
    let crate_folder = std::env::var_os("CARGO_MANIFEST_DIR").unwrap();
    Path::new(&crate_folder).join("../../..")
}

fn features() -> Vec<String> {
    let folder = root().join("rust/crates/features/src");
    let entries = fs::read_dir(folder).unwrap().map(|entry| entry.unwrap());
    entries
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().into_string().unwrap())
        .collect()
}

fn sources() -> Vec<Source> {
    let mut found = Vec::new();
    for feature in features() {
        let folder = root().join("rust/crates/features/src").join(&feature);
        let mut waiting = vec![folder.clone()];
        while let Some(path) = waiting.pop() {
            if path.is_dir() {
                waiting.extend(
                    fs::read_dir(&path)
                        .unwrap()
                        .map(|entry| entry.unwrap().path()),
                );
                continue;
            }
            found.push(Source {
                feature: feature.clone(),
                file: path.strip_prefix(&folder).unwrap().display().to_string(),
                text: fs::read_to_string(&path).unwrap(),
            });
        }
    }
    found
}

fn is_in(source: &Source, part: &str) -> bool {
    source.file == format!("{part}.rs") || source.file.starts_with(&format!("{part}/"))
}

fn report(problems: &[String]) {
    assert!(problems.is_empty(), "\n{}\n", problems.join("\n"));
}

#[test]
fn a_feature_has_the_same_files_as_projects() {
    let sources = sources();
    let list = fs::read_to_string(root().join("rust/crates/features/src/lib.rs")).unwrap();
    let mut problems = Vec::new();
    for feature in features() {
        if !list.contains(&format!("merge({feature}::router())")) {
            problems.push(format!("features/{feature} is in no list, so nobody can call it. Add .merge({feature}::router()) in features/src/lib.rs."));
        }
        for file in FILES {
            if !sources
                .iter()
                .any(|s| s.feature == feature && s.file == file)
            {
                problems.push(format!("features/{feature}/{file} is missing. Start a feature with scripts/new-feature.ts, or copy features/projects."));
            }
        }
        for part in [
            format!("docs/features/{feature}.md"),
            format!("web/src/features/{feature}/index.ts"),
        ] {
            if !root().join(part.replace('_', "-")).exists() {
                problems.push(format!("{} is missing. Every feature has its page on the map and its screen; copy the one of projects.", part.replace('_', "-")));
            }
        }
    }
    report(&problems);
}

/// Something at a line that a feature does not do. `rule` is the name an exception uses.
struct Finding {
    line: usize,
    rule: &'static str,
    message: &'static str,
}

fn has_no_tenant(from_query: &str) -> bool {
    // The statement ends where it is bound or run. Reading on would find the tenant_id of the next
    // function and miss a query that has none.
    let end = [".bind(", ".fetch", ".execute("]
        .iter()
        .filter_map(|call| from_query.find(call))
        .min();
    let statement = &from_query[..end.unwrap_or(from_query.len())];
    // `SELECT now()` reads no table, so it has no tenant to filter by.
    let reads_no_table = statement.contains('"')
        && !statement
            .split(|c: char| !c.is_alphanumeric())
            .any(|word| ["FROM", "INTO", "UPDATE"].contains(&word.to_uppercase().as_str()));
    !reads_no_table && !statement.contains("tenant_id")
}

/// Words that a feature's code does not contain: where they are wrong, the rule, what to do instead.
const WORDS: [(&str, Option<&str>, &str, &str); 4] = [
    (
        "AppError::",
        Some("store"),
        "store-rule",
        "decides a rule in the store. Read the row with get_for_update, and let the handler in routes.rs apply the rule and refuse.",
    ),
    (
        "json!(",
        None,
        "hand-json",
        "builds JSON by hand. Return a type from types.rs, so the web gets it too.",
    ),
    ("Deserialize<'de> for ", None, "own-parser", OWN_PARSER),
    ("deserialize_with", None, "own-parser", OWN_PARSER),
];
const OWN_PARSER: &str = "parses a field its own way. Use Nullable for a field that must be sent and may be null; add any other type to crates/platform with its tests.";

fn findings(source: &Source) -> Vec<Finding> {
    let mut found = Vec::new();
    if is_in(source, "tests") {
        return found;
    }
    let text = &source.text;
    let mut add = |index: usize, rule, message| {
        let line = text[..index].matches('\n').count() + 1;
        found.push(Finding {
            line,
            rule,
            message,
        });
    };
    for (index, _) in text.match_indices("sqlx::query") {
        if !is_in(source, "store") {
            add(
                index,
                "sql-place",
                "runs SQL. Move the query into a function in store.rs and call that.",
            );
        }
        if has_no_tenant(&text[index..]) {
            add(
                index,
                "tenant",
                "has no tenant_id. Filter by it (WHERE tenant_id = $1), or one tenant reads another's rows.",
            );
        }
    }
    for (word, part, rule, message) in WORDS {
        if part.is_none_or(|part| is_in(source, part)) {
            for (index, _) in text.match_indices(word) {
                add(index, rule, message);
            }
        }
    }
    for (index, _) in text.match_indices("\nasync fn ") {
        let signature = text[index..].split("->").next().unwrap();
        if is_in(source, "routes") && !signature.contains(": Caller") {
            add(
                index + 1,
                "caller",
                "is a handler that takes no Caller, so anybody can call it. Add `caller: Caller`.",
            );
        }
    }
    found
}

/// The exceptions of a file, `// shape-allow <rule>: <why>`, by line. guard-diff.sh sends a pull request
/// that adds one to the owner.
fn exceptions(source: &Source) -> Vec<(usize, &str)> {
    let lines = source.text.lines().enumerate();
    lines
        .filter_map(|(index, line)| {
            let (rule, why) = line.split_once("// shape-allow ")?.1.split_once(':')?;
            (why.trim().len() >= 10).then_some((index + 1, rule.trim()))
        })
        .collect()
}

/// An exception covers the two lines under it.
fn covers(exception: (usize, &str), finding: &Finding) -> bool {
    let (line, rule) = exception;
    rule == finding.rule && (line..=line + 2).contains(&finding.line)
}

#[test]
fn a_feature_keeps_to_the_shape() {
    let mut problems = Vec::new();
    for source in sources() {
        let place = format!("features/{}/{}", source.feature, source.file);
        let (findings, exceptions) = (findings(&source), exceptions(&source));
        for finding in &findings {
            if !exceptions.iter().any(|one| covers(*one, finding)) {
                let Finding {
                    line,
                    rule,
                    message,
                } = finding;
                problems.push(format!("{place}:{line} {message} [{rule}]"));
            }
        }
        for (line, rule) in exceptions {
            if !findings.iter().any(|finding| covers((line, rule), finding)) {
                problems.push(format!("{place}:{line} allows `{rule}` and nothing under it needs that. Delete the exception."));
            }
        }
    }
    report(&problems);
}

#[test]
fn a_helper_is_written_once() {
    let mut places: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for source in sources().iter().filter(|source| !is_in(source, "tests")) {
        for line in source.text.lines().filter(|line| line.starts_with("fn ")) {
            let name = line[3..].split(['(', '<']).next().unwrap();
            let place = format!("features/{}/{}", source.feature, source.file);
            places.entry(name.to_owned()).or_default().push(place);
        }
    }
    let copies = places.iter().filter(|(_, places)| places.len() > 1);
    let problems: Vec<String> = copies
        .map(|(name, places)| {
            format!(
                "`fn {name}` is in {}. Keep one, in crates/platform, and import it.",
                places.join(" and ")
            )
        })
        .collect();
    report(&problems);
}

#[test]
fn a_table_has_its_tenant_and_times() {
    let mut problems = Vec::new();
    for entry in fs::read_dir(root().join("rust/migrations")).unwrap() {
        let path = entry.unwrap().path();
        let text = fs::read_to_string(&path).unwrap();
        for table in text.split("CREATE TABLE ").skip(1) {
            let name = table.split_whitespace().next().unwrap();
            let body = table.split(");").next().unwrap();
            for column in [
                "tenant_id uuid NOT NULL",
                "created_at timestamptz NOT NULL",
                "updated_at timestamptz NOT NULL",
            ] {
                if !(body.contains(column) || name == "tenants" && column.starts_with("tenant_id"))
                {
                    problems.push(format!(
                        "{}: table {name} has no `{column}`. Copy the columns of projects.",
                        path.display()
                    ));
                }
            }
            // The tables of sign-in are read by token or by email, never as a tenant's list.
            let is_listed = !["tenants", "users", "access_tokens"].contains(&name);
            if is_listed && !text.contains(&format!("ON {name} (tenant_id, id")) {
                problems.push(format!(
                    "{}: table {name} has no index for a tenant's list, so each page reads the rows of every tenant. Add CREATE INDEX ix_{name}_tenant_id_id ON {name} (tenant_id, id).",
                    path.display()
                ));
            }
        }
    }
    report(&problems);
}
