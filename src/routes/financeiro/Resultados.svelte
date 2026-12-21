<script lang="ts">
  // Resultado (recebido − pago) por cliente ou por processo, no período selecionado.
  import { untrack } from "svelte";
  import { api, errorMessage, type PnlRow } from "../../lib/api";
  import EmptyState from "../../lib/components/EmptyState.svelte";
  import PeriodBar from "../../lib/components/PeriodBar.svelte";
  import { formatCaseNumber } from "../../lib/documents";
  import { periodRange } from "../../lib/finance";
  import { fin } from "../../lib/finance-state.svelte";
  import { formatBRL } from "../../lib/format";
  import { router } from "../../lib/router.svelte";
  import { toast } from "../../lib/toast.svelte";
  import { ui } from "../../lib/ui.svelte";

  type By = "client" | "case";
  let by = $state<By>((localStorage.getItem("lawcrm.finance.pnlBy") as By) || "client");
  $effect(() => localStorage.setItem("lawcrm.finance.pnlBy", by));

  let rows = $state<PnlRow[]>([]);
  let loading = $state(true);

  async function load() {
    try {
      rows = await api.finance.pnl(by, periodRange(fin.period));
    } catch (e) {
      toast(errorMessage(e), "error");
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    void [by, fin.period, ui.dataVersion];
    untrack(load);
  });

  const totals = $derived(
    rows.reduce(
      (t, r) => ({ received: t.received + r.received, paid: t.paid + r.paid, result: t.result + r.result, to_receive: t.to_receive + r.to_receive }),
      { received: 0, paid: 0, result: 0, to_receive: 0 },
    ),
  );
  const maxAbs = $derived(Math.max(1, ...rows.map((r) => Math.abs(r.result))));

  function open(r: PnlRow) {
    router.go(by === "client" ? "clientes" : "processos", r.id);
  }
</script>

<PeriodBar />

<div class="bar">
  <div class="views" role="group" aria-label="Agrupar resultado por">
    <button class={{ on: by === "client" }} aria-pressed={by === "client"} onclick={() => (by = "client")}>Por cliente</button>
    <button class={{ on: by === "case" }} aria-pressed={by === "case"} onclick={() => (by = "case")}>Por processo</button>
  </div>
  <span class="muted small">Só entram lançamentos vinculados a {by === "client" ? "um cliente" : "um processo"}.</span>
</div>

{#if !loading && rows.length === 0}
  <div class="card">
    <EmptyState icon="scale" title="Sem resultados neste período"
      text="Vincule lançamentos a clientes ou processos para ver quanto cada um rendeu ao escritório." />
  </div>
{:else if rows.length}
  <div class="card table-wrap">
    <table>
      <thead>
        <tr>
          <th>{by === "client" ? "Cliente" : "Processo"}</th>
          <th class="r">Recebido</th>
          <th class="r">Pago</th>
          <th class="r">Resultado</th>
          <th class="bar-col" aria-hidden="true"></th>
          <th class="r">A receber</th>
        </tr>
      </thead>
      <tbody>
        {#each rows as r (r.id)}
          <tr>
            <td>
              <button class="linkish" onclick={() => open(r)}>
                {by === "case" ? (r.label ? formatCaseNumber(r.label) : "Processo sem número") : r.label}
              </button>
              {#if r.sublabel}<span class="muted sub">{r.sublabel}</span>{/if}
            </td>
            <td class={["r", { pos: r.received > 0 }]}>{formatBRL(r.received)}</td>
            <td class={["r", { neg: r.paid > 0 }]}>{formatBRL(r.paid)}</td>
            <td class={["r", "res", { neg: r.result < 0 }]}>{formatBRL(r.result)}</td>
            <td class="bar-col" aria-hidden="true">
              {#if r.result}
                <span class={["mini", { neg: r.result < 0 }]} style={`width: ${(Math.abs(r.result) / maxAbs) * 100}%`}></span>
              {/if}
            </td>
            <td class="r muted">{r.to_receive ? formatBRL(r.to_receive) : "—"}</td>
          </tr>
        {/each}
      </tbody>
      <tfoot>
        <tr>
          <td>Total ({rows.length})</td>
          <td class="r">{formatBRL(totals.received)}</td>
          <td class="r">{formatBRL(totals.paid)}</td>
          <td class={["r", "res", { neg: totals.result < 0 }]}>{formatBRL(totals.result)}</td>
          <td></td>
          <td class="r">{formatBRL(totals.to_receive)}</td>
        </tr>
      </tfoot>
    </table>
  </div>
{/if}

<style>
  .bar { display: flex; align-items: center; gap: 1rem; margin-bottom: 1rem; flex-wrap: wrap; }
  .small { font-size: 0.85rem; }
  .views { display: flex; border: 1px solid var(--border); border-radius: var(--radius); padding: 2px; gap: 2px; }
  .views button { border: none; padding: 0.3rem 0.8rem; background: transparent; }
  .views button.on { background: var(--accent); color: var(--accent-fg); font-weight: 600; }
  .table-wrap { padding: 0; overflow: auto; }
  table { width: 100%; border-collapse: collapse; font-size: 0.92rem; }
  th, td { padding: 0.55rem 0.9rem; border-bottom: 1px solid var(--border); text-align: left; }
  th { font-size: 0.78rem; text-transform: uppercase; letter-spacing: 0.04em; color: var(--text-muted); background: var(--surface-2); font-weight: 600; }
  tfoot td { font-weight: 650; background: var(--surface-2); border-bottom: none; }
  .r { text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .res { font-weight: 650; }
  .pos { color: var(--success); }
  .neg { color: var(--danger); }
  .sub { display: block; font-size: 0.82rem; }
  .bar-col { width: 18%; min-width: 80px; padding-left: 0; }
  .mini { display: block; height: 8px; border-radius: 4px; background: var(--success); opacity: 0.75; min-width: 2px; }
  .mini.neg { background: var(--danger); }
  .linkish { border: none; background: none; padding: 0; color: var(--text); font: inherit; font-weight: 550; cursor: pointer; text-align: left; }
  .linkish:hover { color: var(--accent); text-decoration: underline; background: none; }
</style>
