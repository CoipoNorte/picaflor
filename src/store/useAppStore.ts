import { create } from "zustand";
import type { ProjectSnapshot, SummaryMode, ThemeMode } from "../types";

interface AppState {
  theme: ThemeMode;
  mode: SummaryMode;
  snapshot: ProjectSnapshot | null;
  projectName: string;
  objective: string;
  excludedPaths: string[];
  output: string;
  busy: boolean;
  setTheme: (value: ThemeMode) => void;
  toggleTheme: () => void;
  setMode: (value: SummaryMode) => void;
  setSnapshot: (value: ProjectSnapshot) => void;
  setProjectName: (value: string) => void;
  setObjective: (value: string) => void;
  setOutput: (value: string) => void;
  setBusy: (value: boolean) => void;
  includeMany: (paths: string[]) => void;
  excludeMany: (paths: string[]) => void;
  includeAll: () => void;
  excludeAll: () => void;
}

const unique = (items: string[]) => Array.from(new Set(items));

export const useAppStore = create<AppState>((set, get) => ({
  theme: "dark",
  mode: "summary",
  snapshot: null,
  projectName: "",
  objective: "",
  excludedPaths: [],
  output: "Picaflor\n\n1. Open una carpeta\n2. Excluye lo que no quieras\n3. Run para generar el resumen\n",
  busy: false,

  setTheme: (value) => set({ theme: value }),
  toggleTheme: () =>
    set((state) => ({
      theme: state.theme === "dark" ? "light" : "dark",
    })),

  setMode: (value) => set({ mode: value }),
  setProjectName: (value) => set({ projectName: value }),
  setObjective: (value) => set({ objective: value }),
  setOutput: (value) => set({ output: value }),
  setBusy: (value) => set({ busy: value }),

  setSnapshot: (value) =>
    set((state) => ({
      snapshot: value,
      projectName: state.projectName.trim() || value.projectName,
      excludedPaths: [],
    })),

  includeMany: (paths) =>
    set((state) => ({
      excludedPaths: state.excludedPaths.filter((item) => !paths.includes(item)),
    })),

  excludeMany: (paths) =>
    set((state) => ({
      excludedPaths: unique([...state.excludedPaths, ...paths]),
    })),

  includeAll: () => set({ excludedPaths: [] }),

  excludeAll: () => {
    const snapshot = get().snapshot;
    if (!snapshot) return;
    set({ excludedPaths: Object.keys(snapshot.files) });
  },
}));