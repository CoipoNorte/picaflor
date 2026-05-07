use crate::models::ProjectSnapshot;
use serde_json::Value as JsonValue;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use toml::Value as TomlValue;

pub fn enrich_snapshot(snapshot: &mut ProjectSnapshot) {
    let root = PathBuf::from(&snapshot.root_path);
    let mut technologies: BTreeSet<String> = BTreeSet::new();
    let mut dependencies: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut notes: Vec<String> = Vec::new();

    if snapshot
        .files
        .values()
        .any(|file| file.relative_path.ends_with(".py"))
    {
        technologies.insert("Python".to_string());
    }

    if snapshot
        .files
        .values()
        .any(|file| file.relative_path.ends_with(".ts") || file.relative_path.ends_with(".tsx"))
    {
        technologies.insert("TypeScript".to_string());
    }

    if snapshot.files.values().any(|file| {
        file.relative_path.ends_with(".js")
            || file.relative_path.ends_with(".jsx")
            || file.relative_path.ends_with(".cjs")
            || file.relative_path.ends_with(".mjs")
    }) {
        technologies.insert("JavaScript".to_string());
    }

    if snapshot
        .files
        .values()
        .any(|file| file.relative_path.ends_with(".rs"))
    {
        technologies.insert("Rust".to_string());
    }

    let package_json = root.join("package.json");
    if let Ok(text) = fs::read_to_string(&package_json) {
        technologies.insert("Node.js".to_string());

        if let Ok(value) = serde_json::from_str::<JsonValue>(&text) {
            let mut deps: Vec<String> = Vec::new();

            for key in ["dependencies", "devDependencies"] {
                if let Some(obj) = value.get(key).and_then(|item| item.as_object()) {
                    deps.extend(obj.keys().cloned());
                    for dep in obj.keys() {
                        add_js_tech(&mut technologies, dep);
                    }
                }
            }

            deps.sort();
            deps.dedup();
            dependencies.insert("npm".to_string(), deps);

            if let Some(obj) = value.get("scripts").and_then(|item| item.as_object()) {
                let mut scripts: Vec<String> = obj.keys().cloned().collect();
                scripts.sort();
                dependencies.insert("npm:scripts".to_string(), scripts);
            }
        }
    }

    let requirements_txt = root.join("requirements.txt");
    if let Ok(text) = fs::read_to_string(&requirements_txt) {
        technologies.insert("Python".to_string());

        let mut items: Vec<String> = text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(str::to_string)
            .collect();

        for item in &items {
            add_python_tech(&mut technologies, item);
        }

        items.sort();
        dependencies.insert("pip".to_string(), items);
    }

    let pyproject = root.join("pyproject.toml");
    if let Ok(text) = fs::read_to_string(&pyproject) {
        technologies.insert("Python".to_string());

        if let Ok(value) = text.parse::<TomlValue>() {
            let mut deps: Vec<String> = Vec::new();

            if let Some(project) = value.get("project") {
                if let Some(items) = project.get("dependencies").and_then(|item| item.as_array()) {
                    for item in items {
                        if let Some(dep) = item.as_str() {
                            deps.push(dep.to_string());
                            add_python_tech(&mut technologies, dep);
                        }
                    }
                }
            }

            if let Some(poetry) = value.get("tool").and_then(|item| item.get("poetry")) {
                if let Some(items) = poetry.get("dependencies").and_then(|item| item.as_table()) {
                    for (key, _) in items {
                        if key != "python" {
                            deps.push(key.to_string());
                            add_python_tech(&mut technologies, key);
                        }
                    }
                }
            }

            deps.sort();
            deps.dedup();

            if !deps.is_empty() {
                dependencies.insert("pyproject".to_string(), deps);
            }
        }
    }

    if root.join("tsconfig.json").exists() {
        technologies.insert("TypeScript".to_string());
    }

    if ["vite.config.ts", "vite.config.js", "vite.config.mjs", "vite.config.cjs"]
        .iter()
        .any(|file| root.join(file).exists())
    {
        technologies.insert("Vite".to_string());
    }

    if root.join("src-tauri").exists() {
        technologies.insert("Tauri".to_string());
        technologies.insert("Rust".to_string());
    }

    if root.join("README.md").exists() {
        notes.push("Se detectó documentación principal en README.md.".to_string());
    }

    notes.push(format!("Archivos visibles detectados: {}.", snapshot.files.len()));
    notes.push(format!(
        "Archivos de texto potencialmente resumibles: {}.",
        snapshot.files.values().filter(|file| file.is_text).count()
    ));

    snapshot.detected_technologies = technologies.into_iter().collect();
    snapshot.dependencies = dependencies;
    snapshot.notes = notes;
}

fn add_js_tech(technologies: &mut BTreeSet<String>, key: &str) {
    match key.to_lowercase().as_str() {
        "react" => {
            technologies.insert("React".to_string());
        }
        "vite" => {
            technologies.insert("Vite".to_string());
        }
        "typescript" => {
            technologies.insert("TypeScript".to_string());
        }
        "zustand" => {
            technologies.insert("Zustand".to_string());
        }
        "bootstrap" => {
            technologies.insert("Bootstrap 5".to_string());
        }
        "bootstrap-icons" => {
            technologies.insert("Bootstrap Icons".to_string());
        }
        "@tauri-apps/api" | "@tauri-apps/cli" | "@tauri-apps/plugin-dialog" => {
            technologies.insert("Tauri".to_string());
        }
        _ => {}
    }
}

fn add_python_tech(technologies: &mut BTreeSet<String>, key: &str) {
    let value = key.to_lowercase();

    if value.contains("fastapi") {
        technologies.insert("FastAPI".to_string());
    }
    if value.contains("flask") {
        technologies.insert("Flask".to_string());
    }
    if value.contains("django") {
        technologies.insert("Django".to_string());
    }
    if value.contains("customtkinter") {
        technologies.insert("CustomTkinter".to_string());
    }
}