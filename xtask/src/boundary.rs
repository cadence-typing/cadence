//! A-01: Tauten checks tier and layer order. Cadence additionally restricts
//! the exact dependency graph, even between adapters in the same layer.

use std::collections::BTreeSet;
use std::process::Command;

use serde::Deserialize;

struct Member {
    name: &'static str,
    tier: &'static str,
    layer: &'static str,
    allowed: &'static [&'static str],
}

const fn member(
    name: &'static str,
    tier: &'static str,
    layer: &'static str,
    allowed: &'static [&'static str],
) -> Member {
    Member {
        name,
        tier,
        layer,
        allowed,
    }
}

const KERNEL: &str = "cadence-kernel";
const CORE: &str = "cadence-core";
const TRAINER: &str = "cadence-trainer";
const ENGINE: &str = "cadence-engine";
const DATA: &str = "cadence-data";
const TUI: &str = "cadence-tui";
const RUNTIME: &str = "cadence-runtime";
const DRIVER: &str = "cadence-driver";

/// Innermost first, with the two adapters deliberately at the same depth.
const MEMBERS: &[Member] = &[
    member(KERNEL, "kernel", "kernel", &[]),
    member(CORE, "core", "core", &[KERNEL]),
    member(TRAINER, "core", "planning", &[CORE]),
    member(ENGINE, "core", "reducer", &[CORE, TRAINER]),
    member(DATA, "edge", "adapters", &[KERNEL, CORE, TRAINER, ENGINE]),
    member(TUI, "edge", "adapters", &[ENGINE, CORE]),
    member(RUNTIME, "edge", "runtime", &[ENGINE, DATA, CORE, TRAINER]),
    member(DRIVER, "edge", "driver", &[ENGINE, RUNTIME, TUI, CORE]),
    member(
        "cadence",
        "edge",
        "application",
        &[CORE, ENGINE, TRAINER, RUNTIME, DRIVER, TUI, DATA],
    ),
    member("xtask", "edge", "tooling", &[CORE, TRAINER]),
];

#[derive(Deserialize)]
struct Workspace {
    packages: Vec<Package>,
    metadata: serde_json::Value,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    dependencies: Vec<Dependency>,
    metadata: serde_json::Value,
}

#[derive(Deserialize)]
struct Dependency {
    // Cargo reports the actual package here, with any alias in `rename`.
    name: String,
    kind: Option<String>,
}

/// Ask Cargo for every member and its declared dependencies, including
/// inactive targets, inherited names, optional and build dependencies.
/// No lock update, registry access or per-platform graph pruning.
pub fn check() -> Result<(), String> {
    let output = Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--format-version=1",
            "--locked",
            "--offline",
            "--no-deps",
        ])
        .output()
        .map_err(|e| format!("cargo metadata: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let workspace =
        serde_json::from_slice(&output.stdout).map_err(|e| format!("cargo metadata: {e}"))?;
    validate(&workspace)
}

fn validate(workspace: &Workspace) -> Result<(), String> {
    let mut layers: Vec<_> = MEMBERS.iter().map(|m| m.layer).collect();
    layers.dedup();
    if workspace.metadata.pointer("/tauten/layers") != Some(&serde_json::json!(layers)) {
        return Err(format!("expected Tauten layers in order: {layers:?}"));
    }
    let mut unseen: BTreeSet<_> = MEMBERS.iter().map(|m| m.name).collect();
    for package in &workspace.packages {
        let name = package.name.as_str();
        let expected = MEMBERS
            .iter()
            .find(|m| m.name == name)
            .ok_or_else(|| format!("unknown workspace member {name}"))?;
        if !unseen.remove(name) {
            return Err(format!("duplicate workspace member {name}"));
        }
        for (key, wanted) in [("tier", expected.tier), ("layer", expected.layer)] {
            let actual = package
                .metadata
                .pointer(&format!("/tauten/{key}"))
                .and_then(serde_json::Value::as_str);
            if actual != Some(wanted) {
                return Err(format!(
                    "{name}: expected Tauten {key} {wanted}, got {actual:?}"
                ));
            }
        }
        for dep in &package.dependencies {
            // Test fixtures may assemble several layers. No production or
            // build dependency is permitted in the translated kernel.
            if dep.kind.as_deref() == Some("dev") {
                continue;
            }
            let internal = MEMBERS.iter().any(|m| m.name == dep.name);
            if name == KERNEL || (internal && !expected.allowed.contains(&dep.name.as_str())) {
                return Err(format!("{name} -> {} is not an allowed edge", dep.name));
            }
        }
    }
    if !unseen.is_empty() {
        return Err(format!("missing workspace members: {unseen:?}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn workspace() -> Workspace {
        let mut layers: Vec<_> = MEMBERS.iter().map(|m| m.layer).collect();
        layers.dedup();
        Workspace {
            packages: MEMBERS
                .iter()
                .map(|m| Package {
                    name: m.name.to_owned(),
                    dependencies: Vec::new(),
                    metadata: serde_json::json!({"tauten":{"tier":m.tier,"layer":m.layer}}),
                })
                .collect(),
            metadata: serde_json::json!({"tauten":{"layers":layers}}),
        }
    }

    #[test]
    fn missing_or_wrong_authority_is_not_just_a_change_of_label() {
        let mut ws = workspace();
        assert!(validate(&ws).is_ok());
        let original = ws.packages[0].metadata.clone();
        for invalid in [
            serde_json::Value::Null,
            serde_json::json!({"tauten":{"tier":"edge","layer":"kernel"}}),
            serde_json::json!({"tauten":{"tier":"kernel","layer":"core"}}),
        ] {
            ws.packages[0].metadata = invalid;
            assert!(validate(&ws).is_err());
        }
        ws.packages[0].metadata = original;
        ws.metadata = serde_json::Value::Null;
        assert!(validate(&ws).is_err());
    }

    #[test]
    fn renamed_target_build_edge_cannot_cross_between_adapters() -> Result<(), String> {
        let mut ws = workspace();
        let dependency: Dependency = serde_json::from_value(serde_json::json!({
            "name": DATA, "rename":"history", "kind":"build", "target":"cfg(windows)"
        }))
        .map_err(|e| e.to_string())?;
        let tui = ws
            .packages
            .iter_mut()
            .find(|p| p.name == TUI)
            .ok_or("missing tui")?;
        tui.dependencies.push(dependency);
        assert_eq!(
            validate(&ws),
            Err(format!("{TUI} -> {DATA} is not an allowed edge"))
        );
        Ok(())
    }
}
