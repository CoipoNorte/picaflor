use crate::models::{FileEntry, ProjectSnapshot};
use ignore::WalkBuilder;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const DEFAULT_IGNORED_DIRS: &[&str] = &[
    ".git",
    ".hg",
    ".svn",
    ".idea",
    ".vscode",
    "__pycache__",
    ".pytest_cache",
    ".mypy_cache",
    ".ruff_cache",
    ".next",
    ".nuxt",
    ".svelte-kit",
    "node_modules",
    "dist",
    "build",
    "coverage",
    ".venv",
    "venv",
    "env",
    ".tox",
    ".cache",
    "target",
    "out",
];

const DEFAULT_IGNORED_FILES: &[&str] = &[
    ".DS_Store",
    "Thumbs.db",
    "package-lock.json",
    "yarn.lock",
    "pnpm-lock.yaml",
    "bun.lockb",
];

const DEFAULT_IGNORED_EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "webp", "bmp", "ico", "mp4", "mp3", "wav", "ogg", "mov", "avi",
    "zip", "rar", "7z", "pdf", "exe", "dll", "so", "dylib", "woff", "woff2", "ttf", "eot", "jar",
    "class", "pyc", "pyd", "o", "a", "obj", "bin",
];

const TEXT_EXTENSIONS: &[&str] = &[
    "py", "pyi", "js", "jsx", "ts", "tsx", "cjs", "mjs", "json", "html", "css", "scss", "sass",
    "less", "md", "txt", "toml", "yml", "yaml", "ini", "cfg", "conf", "env", "sample", "example",
    "gitignore", "editorconfig", "sh", "bat", "cmd", "ps1", "sql", "xml", "svg", "rs",
];

pub fn scan_project(root_path: &str) -> Result<ProjectSnapshot, String> {
    let root = PathBuf::from(root_path);
    if !root.exists() || !root.is_dir() {
        return Err("La carpeta indicada no existe o no es válida.".to_string());
    }

    let mut files: BTreeMap<String, FileEntry> = BTreeMap::new();
    let mut directories: BTreeSet<String> = BTreeSet::new();

    let walker = WalkBuilder::new(&root)
        .hidden(false)
        .git_ignore(true)
        .git_global(true)
        .git_exclude(true)
        .build();

    for entry in walker.flatten() {
        let path = entry.path();

        if path == root || !path.is_file() {
            continue;
        }

        let Ok(relative) = path.strip_prefix(&root) else {
            continue;
        };

        let rel = normalize_path(relative);
        if rel.is_empty() || should_skip_path(&rel) {
            continue;
        }

        let file_name = path.file_name().and_then(|value| value.to_str()).unwrap_or_default();
        let extension = path
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_lowercase();

        if DEFAULT_IGNORED_FILES.contains(&file_name)
            || DEFAULT_IGNORED_EXTENSIONS.contains(&extension.as_str())
        {
            continue;
        }

        let size = fs::metadata(path).map(|meta| meta.len()).unwrap_or(0);
        let is_text = is_probably_text(path, &extension);

        files.insert(
            rel.clone(),
            FileEntry {
                absolute_path: path.to_string_lossy().to_string(),
                relative_path: rel.clone(),
                size,
                extension,
                is_text,
                included: true,
            },
        );

        let parent = Path::new(&rel)
            .parent()
            .map(normalize_path_buf)
            .unwrap_or_default();

        if !parent.is_empty() {
            let parts: Vec<&str> = parent.split('/').collect();
            for index in 0..parts.len() {
                directories.insert(parts[..=index].join("/"));
            }
        }
    }

    Ok(ProjectSnapshot {
        root_path: root.to_string_lossy().to_string(),
        project_name: root
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("Proyecto")
            .to_string(),
        files,
        directories: directories.into_iter().collect(),
        detected_technologies: Vec::new(),
        dependencies: BTreeMap::new(),
        notes: Vec::new(),
    })
}

fn normalize_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn normalize_path_buf(path: &Path) -> String {
    let value = normalize_path(path);
    if value == "." {
        String::new()
    } else {
        value
    }
}

fn should_skip_path(relative_path: &str) -> bool {
    relative_path
        .split('/')
        .any(|part| DEFAULT_IGNORED_DIRS.contains(&part))
}

fn is_probably_text(path: &Path, extension: &str) -> bool {
    if TEXT_EXTENSIONS.contains(&extension) {
        return true;
    }

    if DEFAULT_IGNORED_EXTENSIONS.contains(&extension) {
        return false;
    }

    fs::read(path)
        .map(|bytes| !bytes.iter().take(4096).any(|byte| *byte == 0))
        .unwrap_or(false)
}