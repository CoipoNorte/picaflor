mod analyzer;
mod models;
mod scanner;
mod summary;

use analyzer::enrich_snapshot;
use models::ProjectSnapshot;
use scanner::scan_project as scan_snapshot;
use summary::{apply_exclusions, generate_summary as build_summary};

#[tauri::command]
fn scan_project(root_path: String) -> Result<ProjectSnapshot, String> {
    let mut snapshot = scan_snapshot(&root_path)?;
    enrich_snapshot(&mut snapshot);
    Ok(snapshot)
}

#[tauri::command]
fn generate_summary(
    root_path: String,
    project_name: String,
    objective: String,
    mode: String,
    excluded_paths: Vec<String>,
) -> Result<String, String> {
    let mut snapshot = scan_snapshot(&root_path)?;
    enrich_snapshot(&mut snapshot);
    apply_exclusions(&mut snapshot, &excluded_paths);
    Ok(build_summary(&snapshot, &project_name, &objective, &mode))
}

#[tauri::command]
fn save_text(path: String, content: String) -> Result<(), String> {
    std::fs::write(path, content).map_err(|error| error.to_string())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            scan_project,
            generate_summary,
            save_text
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}