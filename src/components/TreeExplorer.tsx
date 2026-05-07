import { useEffect, useMemo, useState } from "react";
import { getNodeState } from "../utils/tree";
import type { NodeState, TreeNode } from "../types";

interface TreeExplorerProps {
  nodes: TreeNode[];
  excludedSet: Set<string>;
  onToggleNode: (node: TreeNode, state: NodeState) => void;
}

function stateIcon(state: NodeState) {
  if (state === "excluded") return "bi-x-lg";
  if (state === "partial") return "bi-dash-lg";
  return "bi-check-lg";
}

export default function TreeExplorer({ nodes, excludedSet, onToggleNode }: TreeExplorerProps) {
  const treeKey = useMemo(() => nodes.map((node) => node.path).join("|"), [nodes]);
  const [expanded, setExpanded] = useState<Set<string>>(new Set());

  useEffect(() => {
    const next = new Set<string>();
    nodes.forEach((node) => {
      if (node.kind === "dir") next.add(node.path);
    });
    setExpanded(next);
  }, [treeKey, nodes]);

  const toggleExpanded = (path: string) => {
    setExpanded((current) => {
      const next = new Set(current);
      if (next.has(path)) next.delete(path);
      else next.add(path);
      return next;
    });
  };

  const renderNode = (node: TreeNode, depth = 0) => {
    const state = getNodeState(node, excludedSet);
    const isDir = node.kind === "dir";
    const isOpen = isDir && expanded.has(node.path);

    return (
      <div key={node.id} className="tree-branch">
        <div
          className={`tree-row state-${state}`}
          style={{ paddingLeft: `${10 + depth * 16}px` }}
          onClick={() => {
            if (isDir) toggleExpanded(node.path);
          }}
        >
          <div className="tree-row-main">
            {isDir ? (
              <button
                type="button"
                className="tree-expand-btn"
                onClick={(event) => {
                  event.stopPropagation();
                  toggleExpanded(node.path);
                }}
              >
                <i className={`bi ${isOpen ? "bi-chevron-down" : "bi-chevron-right"}`} />
              </button>
            ) : (
              <span className="tree-expand-spacer" />
            )}

            <i className={`bi ${isDir ? (isOpen ? "bi-folder2-open" : "bi-folder2") : "bi-file-earmark-text"} tree-file-icon`} />
            <span className="tree-name">
              {node.name}
              {isDir ? "/" : ""}
            </span>
          </div>

          <button
            type="button"
            className={`tree-state-btn state-${state}`}
            onClick={(event) => {
              event.stopPropagation();
              onToggleNode(node, state);
            }}
          >
            <i className={`bi ${stateIcon(state)}`} />
          </button>
        </div>

        {isDir && isOpen && node.children.length > 0 && (
          <div>{node.children.map((child) => renderNode(child, depth + 1))}</div>
        )}
      </div>
    );
  };

  return <div className="tree-shell">{nodes.map((node) => renderNode(node))}</div>;
}