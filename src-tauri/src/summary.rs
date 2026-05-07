use crate::models::{FileEntry, ProjectSnapshot};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

pub fn apply_exclusions(snapshot: &mut ProjectSnapshot, excluded_paths: &[String]) {
    let excluded: BTreeSet<String> = excluded_paths.iter().cloned().collect();

    for (path, file) in snapshot.files.iter_mut() {
        if excluded.contains(path) {
            file.included = false;
        }
    }
}

pub fn generate_summary(snapshot: &ProjectSnapshot, project_name: &str, objective: &str, mode: &str) -> String {
    let selected_name = if project_name.trim().is_empty() {
        snapshot.project_name.clone()
    } else {
        project_name.trim().to_string()
    };

    let included_files: Vec<&FileEntry> = snapshot.files.values().filter(|file| file.included).collect();
    let included_text_files: Vec<&FileEntry> = included_files.iter().copied().filter(|file| file.is_text).collect();
    let important_files = important_files(snapshot);

    let mut lines = vec![
        format!("# Proyecto: {}", selected_name),
        String::new(),
        "## Contexto general".to_string(),
        format!("- Ruta raíz: `{}`", snapshot.root_path),
        format!("- Archivos incluidos: **{}**", included_files.len()),
        format!("- Archivos de texto incluidos: **{}**", included_text_files.len()),
        format!(
            "- Archivos omitidos manualmente: **{}**",
            snapshot.files.values().filter(|file| !file.included).count()
        ),
    ];

    if !objective.trim().is_empty() {
        lines.push(format!("- Objetivo indicado por el usuario: {}", objective.trim()));
    }

    lines.push(String::new());
    lines.push("## Tecnologías detectadas".to_string());

    if snapshot.detected_technologies.is_empty() {
        lines.push("- No se detectaron tecnologías con alta confianza.".to_string());
    } else {
        for tech in &snapshot.detected_technologies {
            lines.push(format!("- {}", tech));
        }
    }

    if !snapshot.dependencies.is_empty() {
        lines.push(String::new());
        lines.push("## Dependencias y contexto técnico".to_string());

        for (source, deps) in &snapshot.dependencies {
            lines.push(format!("### {}", source));
            for dep in deps.iter().take(30) {
                lines.push(format!("- {}", dep));
            }
            if deps.len() > 30 {
                lines.push(format!("- ... y {} más", deps.len() - 30));
            }
        }
    }

    if !snapshot.notes.is_empty() {
        lines.push(String::new());
        lines.push("## Observaciones de escaneo".to_string());
        for note in &snapshot.notes {
            lines.push(format!("- {}", note));
        }
    }

    lines.push(String::new());
    lines.push("## Estructura incluida".to_string());
    lines.push("```text".to_string());

    for line in render_tree_lines(
        &included_files
            .iter()
            .map(|file| file.relative_path.as_str())
            .collect::<Vec<&str>>(),
    ) {
        lines.push(line);
    }

    lines.push("```".to_string());

    if !important_files.is_empty() {
        lines.push(String::new());
        lines.push("## Archivos clave detectados".to_string());

        for path in &important_files {
            if let Some(file) = snapshot.files.get(path) {
                if file.included {
                    lines.push(format!("- `{}`", path));
                }
            }
        }
    }

    lines.push(String::new());
    lines.push("## Resumen funcional por archivo".to_string());

    if included_text_files.is_empty() {
        lines.push("- No hay archivos de texto incluidos para resumir.".to_string());
        return lines.join("\n");
    }

    for file in included_text_files {
        let content = read_text_limited(Path::new(&file.absolute_path), 16_000);

        lines.push(String::new());
        lines.push(format!("### {}", file.relative_path));
        lines.push(describe_file(file, &content));

        if (mode == "hybrid" && important_files.contains(&file.relative_path)) || mode == "full" {
            let code = read_text_limited(Path::new(&file.absolute_path), 12_000);
            if !code.trim().is_empty() {
                lines.push(String::new());
                lines.push(format!("```{}", language_for(&file.extension)));
                lines.push(code);
                lines.push("```".to_string());
            }
        }
    }

    lines.join("\n")
}

fn read_text_limited(path: &Path, limit: usize) -> String {
    fs::read_to_string(path)
        .map(|text| text.chars().take(limit).collect())
        .unwrap_or_default()
}

fn render_tree_lines(paths: &[&str]) -> Vec<String> {
    #[derive(Default)]
    struct Node {
        children: BTreeMap<String, Node>,
    }

    fn insert(node: &mut Node, path: &str) {
        let mut current = node;
        for part in path.split('/') {
            current = current.children.entry(part.to_string()).or_default();
        }
    }

    fn walk(node: &Node, prefix: String, lines: &mut Vec<String>) {
        let items: Vec<(&String, &Node)> = node.children.iter().collect();
        let len = items.len();

        for (index, (name, child)) in items.iter().enumerate() {
            let is_last = index + 1 == len;
            let connector = if is_last { "└── " } else { "├── " };

            lines.push(format!("{}{}{}", prefix, connector, name));

            let next_prefix = if is_last {
                format!("{}    ", prefix)
            } else {
                format!("{}│   ", prefix)
            };

            walk(child, next_prefix, lines);
        }
    }

    let mut root = Node::default();
    for path in paths {
        insert(&mut root, path);
    }

    let mut lines = Vec::new();
    walk(&root, String::new(), &mut lines);
    lines
}

fn important_files(snapshot: &ProjectSnapshot) -> BTreeSet<String> {
    let mut result = BTreeSet::new();
    let exact = [
        "package.json",
        "requirements.txt",
        "pyproject.toml",
        "README.md",
        "tsconfig.json",
        "vite.config.ts",
        "vite.config.js",
        "vite.config.mjs",
        "vite.config.cjs",
    ];

    for path in snapshot.files.keys() {
        let name = Path::new(path)
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or_default();

        if exact.contains(&name)
            || path.contains("/app.")
            || path.contains("/main.")
            || path.contains("/index.")
            || path.contains("/store/")
            || path.contains("/routes/")
            || path.contains("/router/")
            || path.contains("/src-tauri/")
        {
            result.insert(path.clone());
        }
    }

    result
}

fn describe_file(file: &FileEntry, content: &str) -> String {
    let line_count = content.lines().count();
    let imports = extract_imports(content);
    let symbols = extract_symbols(content);

    let mut parts = vec![
        format!("Propósito estimado: {}", infer_purpose(&file.relative_path, content)),
        format!("Tamaño aproximado: {} líneas visibles analizadas.", line_count),
    ];

    if !imports.is_empty() {
        parts.push(format!("Dependencias o módulos referenciados: {}.", imports.join(", ")));
    }

    if !symbols.is_empty() {
        parts.push(format!("Elementos principales detectados: {}.", symbols.join(", ")));
    }

    parts.join(" ")
}

fn infer_purpose(path: &str, content: &str) -> String {
    let lower = path.to_lowercase();
    let name = Path::new(path)
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_lowercase();

    if name == "package.json" {
        return "archivo de configuración principal para ecosistema Node.js que declara scripts, dependencias y metadatos del proyecto.".to_string();
    }
    if name == "requirements.txt" {
        return "archivo de dependencias Python usado para instalar librerías necesarias del proyecto.".to_string();
    }
    if name == "pyproject.toml" {
        return "archivo moderno de configuración Python con metadatos, build system y posibles dependencias.".to_string();
    }
    if name.starts_with("readme") {
        return "documentación principal del proyecto, útil para entender objetivos, uso y decisiones técnicas.".to_string();
    }
    if name.starts_with("main.") {
        return "punto de entrada principal desde donde suele arrancar la aplicación.".to_string();
    }
    if name.starts_with("app.") {
        return "componente o módulo raíz que normalmente organiza la estructura general de la aplicación.".to_string();
    }
    if lower.contains("/store/") {
        return "módulo de estado global o compartido que centraliza datos y acciones del proyecto.".to_string();
    }
    if lower.contains("/components/") {
        return "componente reutilizable de interfaz que encapsula parte de la UI.".to_string();
    }
    if lower.contains("/pages/") || lower.contains("/views/") {
        return "pantalla o vista de alto nivel que representa una sección funcional de la aplicación.".to_string();
    }
    if lower.contains("/routes/") || lower.contains("/router/") {
        return "configuración de navegación o enrutamiento entre pantallas o endpoints.".to_string();
    }
    if lower.ends_with(".rs") || lower.contains("/src-tauri/") {
        return "módulo Rust del backend de Tauri encargado de lógica nativa, comandos o acceso al sistema.".to_string();
    }
    if lower.ends_with(".css") || lower.ends_with(".scss") {
        return "archivo de estilos que define apariencia visual, layout o tema de la interfaz.".to_string();
    }
    if lower.ends_with(".json") {
        return "archivo estructurado de configuración o datos consumidos por la aplicación.".to_string();
    }
    if lower.ends_with(".md") {
        return "archivo de documentación o notas del proyecto.".to_string();
    }
    if lower.ends_with(".html") {
        return "documento base o plantilla HTML usada por la aplicación.".to_string();
    }
    if lower.ends_with(".ts")
        || lower.ends_with(".tsx")
        || lower.ends_with(".js")
        || lower.ends_with(".jsx")
        || lower.ends_with(".cjs")
        || lower.ends_with(".mjs")
    {
        if content.contains("return (") || content.contains("<div") || content.contains("useState(") {
            return "módulo de interfaz o componente con lógica de presentación y comportamiento.".to_string();
        }
        return "módulo de lógica, configuración o integración del proyecto.".to_string();
    }

    "archivo de soporte que forma parte del funcionamiento general del proyecto.".to_string()
}

fn extract_imports(content: &str) -> Vec<String> {
    let patterns = [
        Regex::new(r#"import\s+.*?\s+from\s+["']([^"']+)["']"#).unwrap(),
        Regex::new(r#"import\s+["']([^"']+)["']"#).unwrap(),
        Regex::new(r#"require\(["']([^"']+)["']\)"#).unwrap(),
        Regex::new(r#"from\s+([a-zA-Z0-9_\.]+)\s+import\s+"#).unwrap(),
    ];

    let mut found = Vec::new();

    for pattern in patterns {
        for capture in pattern.captures_iter(content) {
            if let Some(value) = capture.get(1) {
                let item = value.as_str().to_string();
                if !found.contains(&item) {
                    found.push(item);
                }
            }
        }
    }

    found.into_iter().take(8).collect()
}

fn extract_symbols(content: &str) -> Vec<String> {
    let pattern =
        Regex::new(r#"(?:function|const|class|def|fn)\s+([A-Za-z_][A-Za-z0-9_]*)"#).unwrap();

    pattern
        .captures_iter(content)
        .filter_map(|capture| capture.get(1).map(|item| item.as_str().to_string()))
        .take(10)
        .collect()
}

fn language_for(extension: &str) -> &'static str {
    match extension {
        "py" => "py",
        "ts" => "ts",
        "tsx" => "tsx",
        "js" => "js",
        "jsx" => "jsx",
        "json" => "json",
        "md" => "md",
        "html" => "html",
        "css" => "css",
        "scss" => "scss",
        "toml" => "toml",
        "yml" | "yaml" => "yaml",
        "cjs" | "mjs" => "js",
        "rs" => "rust",
        _ => "txt",
    }
}