interface EditorPanelProps {
  projectName: string;
  objective: string;
  output: string;
  onProjectNameChange: (value: string) => void;
  onObjectiveChange: (value: string) => void;
  onOutputChange: (value: string) => void;
}

export default function EditorPanel({
  projectName,
  objective,
  output,
  onProjectNameChange,
  onObjectiveChange,
  onOutputChange,
}: EditorPanelProps) {
  return (
    <section className="editor-panel">
      <div className="editor-toolbar">
        <input
          className="app-input"
          value={projectName}
          onChange={(event) => onProjectNameChange(event.target.value)}
          placeholder="Nombre del proyecto"
        />

        <input
          className="app-input"
          value={objective}
          onChange={(event) => onObjectiveChange(event.target.value)}
          placeholder="Contexto adicional (opcional)"
        />
      </div>

      <textarea
        className="app-output"
        value={output}
        onChange={(event) => onOutputChange(event.target.value)}
        spellCheck={false}
      />
    </section>
  );
}