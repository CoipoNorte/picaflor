export type SummaryMode = "summary" | "hybrid" | "full";
export type ThemeMode = "dark" | "light";
export type NodeState = "included" | "excluded" | "partial";

export interface FileEntry {
  absolutePath: string;
  relativePath: string;
  size: number;
  extension: string;
  isText: boolean;
  included: boolean;
}

export interface ProjectSnapshot {
  rootPath: string;
  projectName: string;
  files: Record<string, FileEntry>;
  directories: string[];
  detectedTechnologies: string[];
  dependencies: Record<string, string[]>;
  notes: string[];
}

export interface TreeNode {
  id: string;
  path: string;
  name: string;
  kind: "dir" | "file";
  children: TreeNode[];
  filePaths: string[];
}