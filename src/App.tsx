import { useEffect, useMemo, useState } from "react";
import { open, save } from "@tauri-apps/plugin-dialog";
import { invoke } from "@tauri-apps/api/core";
import Topbar from "./components/Topbar";
import TreeExplorer from "./components/TreeExplorer";
import EditorPanel from "./components/EditorPanel";
import { useAppStore } from "./store/useAppStore";
import { buildTree } from "./utils/tree";
import type { NodeState, ProjectSnapshot, TreeNode } from "./types";

export default function App() {
  const {
    theme,
    toggleTheme,
    mode,
    setMode,
    snapshot,
    projectName,
    objective,
    excludedPaths,
    output,
    busy,
    setSnapshot,
    setProjectName,
    setObjective,
    setOutput,
    setBusy,
    includeMany,
    excludeMany,
    includeAll,
    excludeAll,
  } = useAppStore();

  const [status, setStatus] = useState("Abre una carpeta para comenzar.");

  useEffect(() => {
    document.documentElement.setAttribute("data-bs-theme", theme);
  }, [theme]);

  const tree = useMemo(() => buildTree(snapshot), [snapshot]);
  const excludedSet = useMemo(() => new Set(excludedPaths), [excludedPaths]);

  const totalFiles = snapshot ? Object.keys(snapshot.files).length : 0;
  const omittedFiles = excludedPaths.length;
  const includedFiles = totalFiles - omittedFiles;
  const hasProject = Boolean(snapshot);

  const metaText = snapshot
    ? `${includedFiles} incluidos · ${omittedFiles} omitidos${snapshot.detectedTechnologies.length ? ` · ${snapshot.detectedTechnologies.slice(0, 5).join(" · ")}` : ""}`
    : "Listo para abrir un proyecto";

  const handleOpen = async () => {
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        title: "Abrir carpeta del proyecto",
      });

      if (typeof selected !== "string") return;

      setBusy(true);
      setStatus("Escaneando proyecto...");

      const nextSnapshot = await invoke<ProjectSnapshot>("scan_project", {
        rootPath: selected,
      });

      setSnapshot(nextSnapshot);
      setStatus("Proyecto cargado. Excluye lo que no quieras y pulsa Run.");
    } catch {
      setStatus("No se pudo abrir la carpeta.");
    } finally {
      setBusy(false);
    }
  };

  const handleReload = async () => {
    if (!snapshot) return;

    try {
      setBusy(true);
      setStatus("Releyendo proyecto...");

      const nextSnapshot = await invoke<ProjectSnapshot>("scan_project", {
        rootPath: snapshot.rootPath,
      });

      setSnapshot(nextSnapshot);
      setStatus("Proyecto actualizado.");
    } catch {
      setStatus("No se pudo releer el proyecto.");
    } finally {
      setBusy(false);
    }
  };

  const handleRun = async () => {
    if (!snapshot) return;

    try {
      setBusy(true);
      setStatus("Generando resumen...");

      const nextOutput = await invoke<string>("generate_summary", {
        rootPath: snapshot.rootPath,
        projectName: projectName.trim() || snapshot.projectName,
        objective,
        mode,
        excludedPaths,
      });

      setOutput(nextOutput);
      setStatus("Resumen listo para copiar o guardar.");
    } catch {
      setStatus("No se pudo generar el resumen.");
    } finally {
      setBusy(false);
    }
  };

  const handleCopy = async () => {
    if (!output.trim()) return;

    try {
      await navigator.clipboard.writeText(output);
      setStatus("Resumen copiado al portapapeles.");
    } catch {
      setStatus("No se pudo copiar el resumen.");
    }
  };

  const handleSave = async () => {
    if (!output.trim()) return;

    try {
      const path = await save({
        title: "Guardar resumen",
        defaultPath: `${projectName.trim() || snapshot?.projectName || "picaflor"}.md`,
        filters: [
          { name: "Markdown", extensions: ["md"] },
          { name: "Text", extensions: ["txt"] },
        ],
      });

      if (!path) return;

      await invoke("save_text", {
        path,
        content: output,
      });

      setStatus("Resumen guardado correctamente.");
    } catch {
      setStatus("No se pudo guardar el resumen.");
    }
  };

  const handleNodeToggle = (node: TreeNode, state: NodeState) => {
    if (node.kind === "file") {
      if (state === "excluded") includeMany([node.path]);
      else excludeMany([node.path]);
      return;
    }

    if (state === "excluded") includeMany(node.filePaths);
    else excludeMany(node.filePaths);
  };

  return (
    <div className="app-shell">
      <Topbar
        rootPath={snapshot?.rootPath || "Sin carpeta abierta"}
        meta={metaText}
        mode={mode}
        theme={theme}
        busy={busy}
        hasProject={hasProject}
        onModeChange={setMode}
        onOpen={handleOpen}
        onReload={handleReload}
        onRun={handleRun}
        onCopy={handleCopy}
        onSave={handleSave}
        onToggleTheme={toggleTheme}
      />

      <main className="content-grid">
        <aside className="sidebar-panel">
          <div className="sidebar-toolbar">
            <div className="sidebar-count">
              {snapshot ? `${includedFiles} incl · ${omittedFiles} omit` : "Sin árbol todavía"}
            </div>

            <div className="sidebar-actions">
              <button
                type="button"
                className="mini-pill red"
                onClick={excludeAll}
                disabled={!snapshot}
              >
                None
              </button>

              <button
                type="button"
                className="mini-pill green"
                onClick={includeAll}
                disabled={!snapshot}
              >
                All
              </button>
            </div>
          </div>

          <div className="tree-panel">
            <TreeExplorer
              nodes={tree}
              excludedSet={excludedSet}
              onToggleNode={handleNodeToggle}
            />
          </div>
        </aside>

        <EditorPanel
          projectName={projectName}
          objective={objective}
          output={output}
          onProjectNameChange={setProjectName}
          onObjectiveChange={setObjective}
          onOutputChange={setOutput}
        />
      </main>

      <footer className="statusbar">{status}</footer>
    </div>
  );
}