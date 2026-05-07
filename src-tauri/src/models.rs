use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    pub absolute_path: String,
    pub relative_path: String,
    pub size: u64,
    pub extension: String,
    pub is_text: bool,
    pub included: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSnapshot {
    pub root_path: String,
    pub project_name: String,
    pub files: BTreeMap<String, FileEntry>,
    pub directories: Vec<String>,
    pub detected_technologies: Vec<String>,
    pub dependencies: BTreeMap<String, Vec<String>>,
    pub notes: Vec<String>,
}