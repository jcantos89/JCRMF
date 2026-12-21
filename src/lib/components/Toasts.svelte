<script lang="ts">
  import { dismiss, toasts } from "../toast.svelte";
  import Icon from "./Icon.svelte";
</script>

<div class="toasts" role="status" aria-live="polite">
  {#each toasts as t (t.id)}
    <div class="toast {t.kind}" role={t.kind === "error" ? "alert" : undefined}>
      <Icon name={t.kind === "error" ? "alert" : t.kind === "success" ? "check" : "info"} size={16} />
      <span>{t.message}</span>
      <button class="ghost" aria-label="Fechar aviso" onclick={() => dismiss(t.id)}><Icon name="x" size={14} /></button>
    </div>
  {/each}
</div>

<style>
  .toasts { position: fixed; right: 1rem; bottom: 1rem; display: grid; gap: 0.5rem; z-index: 100; }
  .toast {
    display: flex; align-items: center; gap: 0.6rem;
    min-width: 280px; max-width: 420px;
    padding: 0.6rem 0.5rem 0.6rem 0.85rem;
    background: var(--surface); border: 1px solid var(--border);
    border-left: 4px solid var(--accent);
    border-radius: var(--radius); box-shadow: var(--shadow);
    animation: in 0.15s ease-out;
  }
  .toast span { flex: 1; }
  .toast button { padding: 0.25rem; }
  .success { border-left-color: var(--success); }
  .error { border-left-color: var(--danger); }
  @keyframes in { from { transform: translateY(8px); opacity: 0; } }
</style>
