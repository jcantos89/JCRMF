<script lang="ts">
  // Seletor de período: ‹ Dezembro de 2026 ›  [Mês | Ano | Tudo]. Teclas [ e ] navegam.
  import { currentPeriod, periodLabel, shiftPeriod, type Scope } from "../finance";
  import { fin } from "../finance-state.svelte";
  import { todayISO } from "../format";

  const SCOPES: { id: Scope; label: string }[] = [
    { id: "mes", label: "Mês" },
    { id: "ano", label: "Ano" },
    { id: "tudo", label: "Tudo" },
  ];

  const now = currentPeriod(todayISO());
  const isCurrent = $derived(
    fin.period.scope === "tudo" ||
      (fin.period.year === now.year && (fin.period.scope === "ano" || fin.period.month === now.month)),
  );

  function keys(e: KeyboardEvent) {
    const t = e.target as HTMLElement;
    if (["INPUT", "TEXTAREA", "SELECT"].includes(t.tagName) || e.ctrlKey || e.altKey || e.metaKey) return;
    if (document.querySelector("[role=dialog][aria-modal=true]")) return;
    if (e.key === "[") fin.period = shiftPeriod(fin.period, -1);
    else if (e.key === "]") fin.period = shiftPeriod(fin.period, 1);
  }
</script>

<svelte:window onkeydown={keys} />

<div class="period">
  <div class="nav">
    <button class="ghost arrow" disabled={fin.period.scope === "tudo"} aria-label="Período anterior" title="Anterior ( [ )"
      onclick={() => (fin.period = shiftPeriod(fin.period, -1))}>‹</button>
    <strong aria-live="polite">{periodLabel(fin.period)}</strong>
    <button class="ghost arrow" disabled={fin.period.scope === "tudo"} aria-label="Próximo período" title="Próximo ( ] )"
      onclick={() => (fin.period = shiftPeriod(fin.period, 1))}>›</button>
    {#if !isCurrent}
      <button class="ghost now" onclick={() => (fin.period = { ...now, scope: fin.period.scope })}>
        {fin.period.scope === "ano" ? "Este ano" : "Este mês"}
      </button>
    {/if}
  </div>
  <div class="views" role="group" aria-label="Agrupar por">
    {#each SCOPES as s (s.id)}
      <button class={{ on: fin.period.scope === s.id }} aria-pressed={fin.period.scope === s.id}
        onclick={() => (fin.period = { ...fin.period, scope: s.id })}>{s.label}</button>
    {/each}
  </div>
</div>

<style>
  .period { display: flex; align-items: center; justify-content: space-between; gap: 1rem; flex-wrap: wrap; margin-bottom: 1rem; }
  .nav { display: flex; align-items: center; gap: 0.35rem; }
  .nav strong { min-width: 11rem; text-align: center; font-size: 1.05rem; }
  .arrow { font-size: 1.3rem; line-height: 1; padding: 0.15rem 0.6rem; }
  .now { font-size: 0.85rem; color: var(--accent); }
  .views { display: flex; border: 1px solid var(--border); border-radius: var(--radius); padding: 2px; gap: 2px; }
  .views button { border: none; padding: 0.3rem 0.8rem; background: transparent; }
  .views button.on { background: var(--accent); color: var(--accent-fg); font-weight: 600; }
</style>
