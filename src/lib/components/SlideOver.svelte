<script lang="ts">
  // Painel lateral para criar/editar inline. ESC fecha; foco preso dentro.
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";

  let {
    open = $bindable(false),
    title,
    children,
    footer,
    onsubmitshortcut,
    wide = false,
  }: {
    open: boolean;
    title: string;
    children: Snippet;
    footer?: Snippet;
    /** Chamado com Ctrl+Enter ou Ctrl+S dentro do painel. */
    onsubmitshortcut?: () => void;
    /** Painel mais largo (leitura de textos longos). */
    wide?: boolean;
  } = $props();

  let panel = $state<HTMLElement>();
  let restoreFocus: HTMLElement | null = null;

  $effect(() => {
    if (open && panel) {
      restoreFocus = document.activeElement as HTMLElement | null;
      const first =
        panel.querySelector<HTMLElement>("[data-autofocus]") ??
        panel.querySelector<HTMLElement>("input:not([type=hidden]), select, textarea") ??
        panel.querySelector<HTMLElement>("button:not(.close)");
      (first ?? panel).focus();
      return () => restoreFocus?.focus();
    }
  });

  function onkeydown(e: KeyboardEvent) {
    if (onsubmitshortcut && (e.ctrlKey || e.metaKey) && (e.key === "Enter" || e.key.toLowerCase() === "s")) {
      e.preventDefault();
      e.stopPropagation();
      onsubmitshortcut();
    } else if (e.key === "Escape") {
      e.stopPropagation();
      open = false;
    } else if (e.key === "Tab" && panel) {
      const f = [...panel.querySelectorAll<HTMLElement>("a, button, input, select, textarea, [tabindex]")].filter(
        (el) => !el.hasAttribute("disabled") && el.tabIndex >= 0,
      );
      if (!f.length) return;
      const [first, last] = [f[0], f[f.length - 1]];
      if (e.shiftKey && document.activeElement === first) { last.focus(); e.preventDefault(); }
      else if (!e.shiftKey && document.activeElement === last) { first.focus(); e.preventDefault(); }
    }
  }
</script>

{#if open}
  <div class="scrim" onclick={() => (open = false)} aria-hidden="true"></div>
  <div class={["panel", { wide }]} role="dialog" aria-modal="true" aria-label={title} tabindex="-1" bind:this={panel} {onkeydown}>
    <header>
      <!-- Voltar à esquerda: longe do "fechar" da janela (canto direito no Windows e Linux). -->
      <button class="ghost close back" title="Voltar (Esc)" onclick={() => (open = false)}>
        <Icon name="chevron-left" size={18} /><span>Voltar</span>
      </button>
      <h2>{title}</h2>
    </header>
    <div class="body">{@render children()}</div>
    {#if footer}<footer>{@render footer()}</footer>{/if}
  </div>
{/if}

<style>
  .scrim { position: fixed; inset: 0; background: rgba(0, 0, 0, 0.25); z-index: 40; }
  .panel {
    position: fixed; top: 0; right: 0; bottom: 0; z-index: 50;
    width: min(480px, 92vw);
    background: var(--surface); border-left: 1px solid var(--border); box-shadow: var(--shadow);
    display: flex; flex-direction: column;
    animation: slide 0.18s ease-out;
  }
  .panel.wide { width: min(760px, 94vw); }
  .panel:focus { outline: none; }
  header { display: flex; align-items: center; justify-content: space-between; gap: 1rem; padding: 0.85rem 1.25rem 0.85rem 0.75rem; border-bottom: 1px solid var(--border); }
  header h2 { text-align: right; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .back { display: inline-flex; align-items: center; gap: 0.25rem; padding: 0.35rem 0.6rem 0.35rem 0.35rem; font-weight: 600; flex: none; }
  .body { flex: 1; overflow: auto; padding: 1.25rem; display: grid; gap: 1rem; align-content: start; }
  footer { display: flex; justify-content: flex-end; gap: 0.5rem; padding: 0.9rem 1.25rem; border-top: 1px solid var(--border); }
  @keyframes slide { from { transform: translateX(24px); opacity: 0; } }
</style>
