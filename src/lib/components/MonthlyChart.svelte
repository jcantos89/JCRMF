<script lang="ts">
  // Receitas × despesas realizadas por mês: colunas agrupadas em SVG (sem dependências, offline).
  // Paleta validada (slots 1 e 2 da paleta de referência) para claro e escuro; tooltip no hover e no teclado;
  // visão em tabela como alternativa acessível.
  import type { MonthPoint } from "../api";
  import { compactBRL, monthLong, monthShort, niceScale } from "../chart";
  import { formatBRL } from "../format";

  let { data }: { data: MonthPoint[] } = $props();

  let width = $state(600);
  let active = $state<number | null>(null);
  let asTable = $state(false);

  const H = 230;
  const M = { top: 10, right: 6, bottom: 26, left: 66 };
  const plotW = $derived(Math.max(120, width - M.left - M.right));
  const plotH = H - M.top - M.bottom;
  const band = $derived(plotW / Math.max(1, data.length));
  const barW = $derived(Math.max(4, Math.min(20, (band - 14) / 2)));
  const scale = $derived(niceScale(Math.max(0, ...data.flatMap((d) => [d.income, d.expense]))));
  const y = (v: number) => M.top + plotH * (1 - v / scale.top);
  const base = M.top + plotH;
  const x0 = (i: number) => M.left + i * band + band / 2 - barW - 1; // 2px de respiro entre as colunas

  /** Coluna com topo arredondado (4px) e base reta. */
  function bar(x: number, v: number): string {
    const top = y(v);
    const h = base - top;
    if (h <= 0.5) return "";
    const r = Math.min(4, h, barW / 2);
    return `M${x},${base}V${top + r}Q${x},${top} ${x + r},${top}H${x + barW - r}Q${x + barW},${top} ${x + barW},${top + r}V${base}Z`;
  }

  const empty = $derived(data.every((d) => !d.income && !d.expense));
  const cur = $derived(active != null ? data[active] : null);

  function keys(e: KeyboardEvent) {
    if (!data.length) return;
    const i = active ?? data.length - 1;
    if (e.key === "ArrowLeft") active = Math.max(0, i - 1);
    else if (e.key === "ArrowRight") active = Math.min(data.length - 1, i + 1);
    else if (e.key === "Home") active = 0;
    else if (e.key === "End") active = data.length - 1;
    else if (e.key === "Escape" && active != null) active = null;
    else return;
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<div class="viz-root">
  <div class="head">
    <div class="legend" aria-hidden={asTable}>
      <span><i class="sw s1"></i>Receitas</span>
      <span><i class="sw s2"></i>Despesas</span>
    </div>
    <button class="ghost toggle" onclick={() => (asTable = !asTable)} aria-pressed={asTable}>
      {asTable ? "Ver gráfico" : "Ver tabela"}
    </button>
  </div>

  {#if asTable}
    <table>
      <thead><tr><th>Mês</th><th class="r">Receitas</th><th class="r">Despesas</th><th class="r">Resultado</th></tr></thead>
      <tbody>
        {#each data as d (d.month)}
          <tr>
            <td>{monthLong(d.month)}</td>
            <td class="r">{formatBRL(d.income)}</td>
            <td class="r">{formatBRL(d.expense)}</td>
            <td class="r strong">{formatBRL(d.income - d.expense)}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {:else}
    <!-- Grupo focável: setas percorrem os meses e a região aria-live anuncia os valores. -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
    <div class="plot" bind:clientWidth={width} tabindex="0" role="group" onkeydown={keys}
      onfocus={() => (active ??= data.length - 1)} onblur={() => (active = null)}
      aria-label="Receitas e despesas realizadas por mês. Use as setas para percorrer os meses.">
      <svg width={width} height={H} aria-hidden="true">
        {#each scale.ticks as t (t)}
          <line class={t === 0 ? "baseline" : "grid"} x1={M.left} x2={M.left + plotW} y1={y(t)} y2={y(t)} />
          <text class="tick" x={M.left - 8} y={y(t)} dy="0.32em" text-anchor="end">{compactBRL(t)}</text>
        {/each}
        {#each data as d, i (d.month)}
          {#if active === i}
            <rect class="wash" x={M.left + i * band + 2} y={M.top} width={band - 4} height={plotH} rx="4" />
          {/if}
          <path class="s1" d={bar(x0(i), d.income)} />
          <path class="s2" d={bar(x0(i) + barW + 2, d.expense)} />
          <text class={["tick", { on: active === i }]} x={M.left + i * band + band / 2} y={H - 8} text-anchor="middle">
            {monthShort(d.month, i === 0 || d.month.endsWith("-01"))}
          </text>
          <!-- alvo de hover maior que as colunas -->
          <rect class="hit" x={M.left + i * band} y={M.top} width={band} height={plotH + M.bottom}
            role="presentation" onpointerenter={() => (active = i)} onpointerleave={() => (active = null)} />
        {/each}
      </svg>

      {#if empty}
        <p class="empty muted">Sem receitas ou despesas realizadas nos últimos 12 meses.</p>
      {/if}

      {#if cur && active != null}
        <div class={["tip", { flip: (active + 0.5) / data.length > 0.62 }]}
          style={`left: ${M.left + active * band + band / 2}px; top: ${M.top}px`}>
          <strong>{monthLong(cur.month)}</strong>
          <span><i class="sw s1"></i>Receitas <b>{formatBRL(cur.income)}</b></span>
          <span><i class="sw s2"></i>Despesas <b>{formatBRL(cur.expense)}</b></span>
          <span class="res">Resultado <b>{formatBRL(cur.income - cur.expense)}</b></span>
        </div>
      {/if}
      <p class="sr-only" aria-live="polite">
        {cur ? `${monthLong(cur.month)}: receitas ${formatBRL(cur.income)}, despesas ${formatBRL(cur.expense)}.` : ""}
      </p>
    </div>
  {/if}
</div>

<style>
  .viz-root {
    --series-1: #257de0;
    --series-2: #f47230;
    --grid: #e7e7e7;
    --axis: #c2c2c2;
  }
  @media (prefers-color-scheme: dark) {
    .viz-root {
      --series-1: #338ced;
      --series-2: #e76624;
      --grid: #303030;
      --axis: #474747;
    }
  }
  .head { display: flex; align-items: center; justify-content: space-between; margin-bottom: 0.4rem; }
  .legend { display: flex; gap: 1rem; font-size: 0.85rem; color: var(--text-muted); }
  .legend span { display: inline-flex; align-items: center; gap: 0.4rem; }
  .tip span { display: flex; align-items: center; gap: 0.4rem; white-space: nowrap; }
  .sw { display: inline-block; width: 10px; height: 10px; border-radius: 3px; }
  .sw.s1 { background: var(--series-1); }
  .sw.s2 { background: var(--series-2); }
  .toggle { font-size: 0.82rem; padding: 0.2rem 0.5rem; color: var(--accent); }
  .plot { position: relative; outline-offset: 4px; border-radius: 6px; }
  .plot:focus-visible { outline: 2px solid var(--accent); }
  svg { display: block; overflow: visible; }
  .grid { stroke: var(--grid); stroke-width: 1; shape-rendering: crispEdges; }
  .baseline { stroke: var(--axis); stroke-width: 1; shape-rendering: crispEdges; }
  .tick { fill: var(--text-muted); font-size: 11.5px; font-variant-numeric: tabular-nums; }
  .tick.on { fill: var(--text); font-weight: 650; }
  path.s1 { fill: var(--series-1); }
  path.s2 { fill: var(--series-2); }
  .wash { fill: var(--surface-2); }
  .hit { fill: transparent; }
  .empty { position: absolute; inset: 40% 0 auto; text-align: center; margin: 0; font-size: 0.9rem; }
  .tip {
    position: absolute; transform: translateX(14px); pointer-events: none; z-index: 2;
    display: grid; gap: 0.2rem; min-width: 13rem; padding: 0.55rem 0.7rem; font-size: 0.85rem;
    background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius); box-shadow: var(--shadow);
  }
  .tip.flip { transform: translateX(calc(-100% - 14px)); }
  .tip b { margin-left: auto; padding-left: 0.8rem; font-variant-numeric: tabular-nums; }
  .tip .res { border-top: 1px solid var(--border); padding-top: 0.25rem; margin-top: 0.1rem; }
  table { width: 100%; border-collapse: collapse; font-size: 0.88rem; }
  th, td { padding: 0.35rem 0.5rem; border-bottom: 1px solid var(--border); text-align: left; }
  th { font-size: 0.76rem; text-transform: uppercase; letter-spacing: 0.04em; color: var(--text-muted); font-weight: 600; }
  .r { text-align: right; font-variant-numeric: tabular-nums; }
  .strong { font-weight: 600; }
</style>
