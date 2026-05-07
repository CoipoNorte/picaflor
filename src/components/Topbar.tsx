import type { SummaryMode, ThemeMode } from "../types";

interface TopbarProps {
  rootPath: string;
  meta: string;
  mode: SummaryMode;
  theme: ThemeMode;
  busy: boolean;
  hasProject: boolean;
  onModeChange: (mode: SummaryMode) => void;
  onOpen: () => void;
  onReload: () => void;
  onRun: () => void;
  onCopy: () => void;
  onSave: () => void;
  onToggleTheme: () => void;
}

const modes: SummaryMode[] = ["summary", "hybrid", "full"];

interface ActionDef {
  icon: string;
  label: string;
  color: string;
  onClick: () => void;
  disabled: boolean;
}

export default function Topbar({
  rootPath,
  meta,
  mode,
  theme,
  busy,
  hasProject,
  onModeChange,
  onOpen,
  onReload,
  onRun,
  onCopy,
  onSave,
  onToggleTheme,
}: TopbarProps) {
  const actions: ActionDef[] = [
    { icon: "bi-folder2-open", label: "Open", color: "blue", onClick: onOpen, disabled: busy },
    { icon: "bi-arrow-repeat", label: "Reload", color: "indigo", onClick: onReload, disabled: busy || !hasProject },
    { icon: busy ? "bi-hourglass-split" : "bi-play-fill", label: "Run", color: "green", onClick: onRun, disabled: busy || !hasProject },
    { icon: "bi-copy", label: "Copy", color: "violet", onClick: onCopy, disabled: false },
    { icon: "bi-download", label: "Save", color: "cyan", onClick: onSave, disabled: false },
    { icon: theme === "dark" ? "bi-sun" : "bi-moon-stars", label: "Theme", color: "slate", onClick: onToggleTheme, disabled: false },
  ];

  return (
    <header className="topbar">
      <div className="topbar-info">
        <div className="topbar-path">{rootPath}</div>
        <div className="topbar-meta">{meta}</div>
      </div>

      <div className="mode-pills">
        {modes.map((item) => (
          <button
            key={item}
            type="button"
            className={`mode-pill ${mode === item ? "active" : ""}`}
            onClick={() => onModeChange(item)}
          >
            {item}
          </button>
        ))}
      </div>

      <div className="topbar-actions">
        {actions.map((action) => (
          <button
            key={action.label}
            type="button"
            className={`action-icon ${action.color}`}
            onClick={action.onClick}
            disabled={action.disabled}
            title={action.label}
          >
            <i className={`bi ${action.icon}`} />
          </button>
        ))}
      </div>
    </header>
  );
}