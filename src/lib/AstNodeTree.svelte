<script lang="ts">
  import Self from './AstNodeTree.svelte';
  import type { AstNodeDto } from './types';

  interface Props {
    node: AstNodeDto;
    activeNodeId: number | null;
    onSelectNode: (node: AstNodeDto) => void;
    depth?: number;
  }

  let { node, activeNodeId, onSelectNode, depth = 0 }: Props = $props();

  let expanded = $state(true);
  let hasChildren = $derived(node.children.length > 0);
  let isActive = $derived(node.id === activeNodeId);

  function handleClick() {
    onSelectNode(node);
  }

  function toggleExpand(e: MouseEvent) {
    e.stopPropagation();
    expanded = !expanded;
  }
</script>

<div class="tree-item">
  <div
    class="node-row"
    class:active={isActive}
    style="padding-left: {depth * 14 + 6}px"
    onclick={handleClick}
    role="button"
    tabindex="0"
    onkeydown={(e) => e.key === 'Enter' && handleClick()}
  >
    {#if hasChildren}
      <button class="toggle-btn" onclick={toggleExpand} aria-label="Toggle children">
        {expanded ? '▾' : '▸'}
      </button>
    {:else}
      <span class="leaf-spacer">•</span>
    {/if}

    <span class="kind" class:unnamed={!node.isNamed}>{node.kind}</span>

    <span class="badge" class:named-badge={node.isNamed}>
      {node.isNamed ? 'named' : 'anon'}
    </span>

    <span class="coords">
      [{node.startLine + 1}]
    </span>

    {#if node.text !== null}
      <span class="leaf-text" title={node.text}>
        "{node.text.replace(/\s+/g, ' ').slice(0, 32)}"
      </span>
    {/if}
  </div>

  {#if hasChildren && expanded}
    <div class="children">
      {#each node.children as child (child.id)}
        <Self
          node={child}
          {activeNodeId}
          {onSelectNode}
          depth={depth + 1}
        />
      {/each}
    </div>
  {/if}
</div>

<style>
  .tree-item {
    font-family: monospace;
    font-size: 13px;
  }

  .node-row {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 3px 8px;
    cursor: pointer;
    border-radius: 4px;
    white-space: nowrap;
  }

  .node-row:hover {
    background-color: #2a2d3a;
  }

  .node-row.active {
    background-color: #264f78;
    color: #ffffff;
  }

  .toggle-btn {
    background: none;
    border: none;
    color: #9ca3af;
    cursor: pointer;
    padding: 0 2px;
    font-size: 12px;
  }

  .leaf-spacer {
    color: #4b5563;
    padding: 0 3px;
  }

  .kind {
    color: #7dd3fc;
    font-weight: 600;
  }

  .kind.unnamed {
    color: #9ca3af;
    font-weight: 400;
  }

  .badge {
    font-size: 10px;
    padding: 1px 4px;
    border-radius: 3px;
    background: #374151;
    color: #9ca3af;
  }

  .badge.named-badge {
    background: #1e3a5f;
    color: #93c5fd;
  }

  .coords {
    color: #6b7280;
    font-size: 11px;
  }

  .leaf-text {
    color: #a7f3d0;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
