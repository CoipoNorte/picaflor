import type { NodeState, ProjectSnapshot, TreeNode } from "../types";

const normalize = (value: string) =>
  value.replace(/\\/g, "/").replace(/^\/+/, "").replace(/\/+$/, "");

const sortNodes = (a: TreeNode, b: TreeNode) => {
  if (a.kind !== b.kind) return a.kind === "dir" ? -1 : 1;
  return a.name.localeCompare(b.name);
};

export const buildTree = (snapshot: ProjectSnapshot | null): TreeNode[] => {
  if (!snapshot) return [];

  const root: TreeNode = {
    id: "root",
    path: "",
    name: "",
    kind: "dir",
    children: [],
    filePaths: [],
  };

  const map = new Map<string, TreeNode>();
  map.set("", root);

  const ensureDir = (path: string) => {
    const clean = normalize(path);
    if (!clean) return root;
    if (map.has(clean)) return map.get(clean)!;

    const parts = clean.split("/");
    const parentPath = parts.slice(0, -1).join("/");
    const parent = ensureDir(parentPath);

    const node: TreeNode = {
      id: `dir:${clean}`,
      path: clean,
      name: parts[parts.length - 1],
      kind: "dir",
      children: [],
      filePaths: [],
    };

    parent.children.push(node);
    map.set(clean, node);
    return node;
  };

  snapshot.directories
    .map(normalize)
    .filter(Boolean)
    .sort()
    .forEach(ensureDir);

  Object.keys(snapshot.files)
    .sort()
    .forEach((filePath) => {
      const clean = normalize(filePath);
      if (!clean || map.has(clean)) return;

      const parts = clean.split("/");
      const parentPath = parts.slice(0, -1).join("/");
      const parent = ensureDir(parentPath);

      const node: TreeNode = {
        id: `file:${clean}`,
        path: clean,
        name: parts[parts.length - 1],
        kind: "file",
        children: [],
        filePaths: [clean],
      };

      parent.children.push(node);
      map.set(clean, node);
    });

  const fillPaths = (node: TreeNode): string[] => {
    if (node.kind === "file") return node.filePaths;
    node.children.sort(sortNodes);
    node.filePaths = node.children.flatMap(fillPaths);
    return node.filePaths;
  };

  root.children.sort(sortNodes);
  root.children.forEach(fillPaths);
  return root.children;
};

export const getNodeState = (node: TreeNode, excluded: Set<string>): NodeState => {
  if (node.kind === "file") {
    return excluded.has(node.path) ? "excluded" : "included";
  }

  if (!node.filePaths.length) return "included";

  const excludedCount = node.filePaths.filter((item) => excluded.has(item)).length;
  if (excludedCount === 0) return "included";
  if (excludedCount === node.filePaths.length) return "excluded";
  return "partial";
};