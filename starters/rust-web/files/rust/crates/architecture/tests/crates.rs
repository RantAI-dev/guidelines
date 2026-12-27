//! Which crate may use which. A new row, or a new name in a row, is the owner's decision.

use std::process::Command;

use serde_json::Value;

const ALLOWED: &[(&str, &[&str])] = &[
    ("platform", &[]),
    ("features", &["platform"]),
    ("server", &["features", "platform"]),
    ("architecture", &[]),
];

#[test]
fn crates_depend_only_downwards() {
    let output = Command::new(env!("CARGO"))
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .output()
        .unwrap();
    let metadata: Value = serde_json::from_slice(&output.stdout).unwrap();
    let packages = metadata["packages"].as_array().unwrap();
    let names: Vec<&str> = packages.iter().filter_map(|p| p["name"].as_str()).collect();

    let mut problems = Vec::new();
    for package in packages {
        let name = package["name"].as_str().unwrap();
        let Some((_, allowed)) = ALLOWED.iter().find(|(row, _)| *row == name) else {
            problems.push(format!(
                "{name} is not in ALLOWED. A feature is a folder in crates/features, not a crate."
            ));
            continue;
        };
        for dependency in package["dependencies"].as_array().unwrap() {
            let used = dependency["name"].as_str().unwrap();
            let is_dev = dependency["kind"] == "dev";
            if names.contains(&used) && !is_dev && !allowed.contains(&used) {
                problems.push(format!(
                    "{name} uses {used}. Move the shared code down into platform."
                ));
            }
        }
    }
    assert!(problems.is_empty(), "\n{}\n", problems.join("\n"));
}
