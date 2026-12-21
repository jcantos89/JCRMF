<script lang="ts">
  import { formatLongDate } from "../format";
  import { ui } from "../ui.svelte";
  import Icon from "./Icon.svelte";
  const isMac = typeof navigator !== "undefined" && /Mac/.test(navigator.platform);
  const mod = isMac ? "⌘" : "Ctrl";
</script>

<header class="topbar">
  <button class="search" onclick={() => (ui.paletteOpen = true)} aria-keyshortcuts="Control+K">
    <Icon name="search" size={16} />
    <span>Buscar clientes, processos ou ações…</span>
    <kbd>{mod}+K</kbd>
  </button>
  <span class="date muted">{formatLongDate()}</span>
</header>

<style>
  .topbar {
    height: var(--topbar-h);
    display: flex; align-items: center; justify-content: space-between; gap: 1rem;
    padding: 0 1.25rem;
    border-bottom: 1px solid var(--border);
    background: var(--surface);
  }
  .search {
    width: min(520px, 60%);
    justify-content: flex-start;
    color: var(--text-muted);
    background: var(--surface-2);
  }
  .search span { flex: 1; text-align: left; }
  .date { font-size: 0.9rem; white-space: nowrap; }
</style>
