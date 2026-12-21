<script lang="ts">
  import { answer, confirmState } from "../confirm.svelte";

  let cancelBtn = $state<HTMLButtonElement>();
  let c = $derived(confirmState.current);
  let restore: HTMLElement | null = null;

  $effect(() => {
    if (c && cancelBtn) {
      restore = document.activeElement as HTMLElement | null;
      cancelBtn.focus(); // foco no botão seguro
      return () => restore?.focus();
    }
  });

  function onkeydown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      answer(false);
    } else if (e.key === "Tab") {
      // dois botões: mantém o foco dentro
      const btns = [...(e.currentTarget as HTMLElement).querySelectorAll("button")];
      const i = btns.indexOf(document.activeElement as HTMLButtonElement);
      btns[(i + (e.shiftKey ? btns.length - 1 : 1)) % btns.length]?.focus();
      e.preventDefault();
    }
  }
</script>

{#if c}
  <div class="scrim" aria-hidden="true"></div>
  <div class="dialog" role="alertdialog" aria-modal="true" aria-labelledby="cf-title" aria-describedby="cf-msg"
    tabindex="-1" {onkeydown}>
    <h2 id="cf-title">{c.title}</h2>
    <p id="cf-msg">{c.message}</p>
    <div class="actions">
      <button bind:this={cancelBtn} onclick={() => answer(false)}>Cancelar</button>
      <button class="danger" onclick={() => answer(true)}>{c.confirmLabel}</button>
    </div>
  </div>
{/if}

<style>
  .scrim { position: fixed; inset: 0; background: rgba(0, 0, 0, 0.4); z-index: 110; }
  .dialog {
    position: fixed; z-index: 120; top: 30vh; left: 50%; transform: translateX(-50%);
    width: min(440px, 92vw); padding: 1.25rem 1.35rem;
    background: var(--surface); border: 1px solid var(--border); border-radius: 12px; box-shadow: var(--shadow);
  }
  .dialog:focus { outline: none; }
  p { margin: 0.6rem 0 1.2rem; color: var(--text-muted); }
  .actions { display: flex; justify-content: flex-end; gap: 0.5rem; }
  .danger { background: var(--danger); color: #fff; border-color: transparent; font-weight: 600; }
  .danger:hover { background: var(--danger); filter: brightness(1.08); }
</style>
