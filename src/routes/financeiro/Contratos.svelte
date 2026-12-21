<script lang="ts">
  // Contratos de honorários: total, recebido, a receber e próximo vencimento.
  import { untrack } from "svelte";
  import { api, errorMessage, type Contract } from "../../lib/api";
  import Badge from "../../lib/components/Badge.svelte";
  import EmptyState from "../../lib/components/EmptyState.svelte";
  import Icon from "../../lib/components/Icon.svelte";
  import { formatCaseNumber } from "../../lib/documents";
  import { formatBRL, formatDate, todayISO } from "../../lib/format";
  import { toast } from "../../lib/toast.svelte";
  import { ui } from "../../lib/ui.svelte";

  let { onopen, onnew }: { onopen: (c: Contract) => void; onnew: () => void } = $props();

  let items = $state<Contract[]>([]);
  let loading = $state(true);
  let hasAny = $state(true);
  let query = $state("");
  let status = $state<string | null>("aberto");
  const today = todayISO();

  async function load() {
    try {
      items = await api.contracts.list({ query: query.trim() || null, status });
      if (items.length === 0 && !query.trim() && status) hasAny = (await api.contracts.list({})).length > 0;
      else hasAny = hasAny || items.length > 0;
    } catch (e) {
      toast(errorMessage(e), "error");
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    void [status, ui.dataVersion];
    const q = query;
    const t = setTimeout(() => untrack(load), q ? 150 : 0);
    return () => clearTimeout(t);
  });

  const totals = $derived(
    items.reduce((t, c) => ({ total: t.total + c.total_cents, received: t.received + c.received_cents, pending: t.pending + c.pending_cents, overdue: t.overdue + c.overdue_cents }),
      { total: 0, received: 0, pending: 0, overdue: 0 }),
  );

  const form = (c: Contract) => (c.payment_kind === "avista" ? "À vista" : `${c.installments}×`);
</script>

{#if !loading && !hasAny}
  <div class="card">
    <EmptyState icon="wallet" title="Nenhum contrato ainda"
      text="Registre o valor total dos honorários, à vista ou parcelado. As parcelas viram recebíveis com aviso de cobrança na véspera."
      action="Novo contrato" onaction={onnew} />
  </div>
{:else}
  <div class="toolbar">
    <div class="search">
      <Icon name="search" size={16} />
      <input bind:value={query} type="search" placeholder="Buscar por cliente, descrição ou processo…" aria-label="Buscar contratos" />
    </div>
    <select bind:value={status} aria-label="Situação" class="sel">
      <option value="aberto">Com parcelas a receber</option>
      <option value="quitado">Quitados</option>
      <option value={null}>Todos</option>
    </select>
  </div>

  {#if loading}
    <p class="muted">Carregando…</p>
  {:else if items.length === 0}
    <div class="card"><p class="muted none">Nenhum contrato {status === "aberto" ? "com parcelas a receber" : status === "quitado" ? "quitado" : ""}{query.trim() ? " para esta busca" : ""}.</p></div>
  {:else}
    <div class="card list">
      <div class="cols head" aria-hidden="true">
        <span>Cliente / contrato</span><span>Forma</span><span class="r">Total</span><span class="r">Recebido</span><span class="r">A receber</span><span>Vencimento</span>
      </div>
      <ul>
        {#each items as c (c.id)}
          <li>
            <button class="cols body" onclick={() => onopen(c)}
              aria-label={`Contrato de ${c.client_name}, ${formatBRL(c.total_cents)}, ${form(c)}`}>
              <span class="who">
                <strong>{c.client_name}</strong>
                <span class="muted">{c.description}{c.case_number ? ` · ${formatCaseNumber(c.case_number)}` : ""}</span>
              </span>
              <span class="kind">{form(c)}<span class="muted prog">{c.received_count}/{c.parcel_count} pagas</span></span>
              <span class="r num">{formatBRL(c.total_cents)}</span>
              <span class="r num pos">{formatBRL(c.received_cents)}</span>
              <span class="r num">
                {formatBRL(c.pending_cents)}
                {#if c.overdue_cents}<span class="late">{formatBRL(c.overdue_cents)} em atraso</span>{/if}
              </span>
              <span class="due">
                {#if c.next_due}
                  <span class={{ late: c.next_due < today }}>{formatDate(c.next_due)}</span>
                {:else}<Badge label="Quitado" tone="green" />{/if}
              </span>
            </button>
          </li>
        {/each}
      </ul>
      <div class="foot">
        <span class="muted count">{items.length} contrato{items.length === 1 ? "" : "s"}</span>
        <span>Total <strong>{formatBRL(totals.total)}</strong></span>
        <span>Recebido <strong class="pos">{formatBRL(totals.received)}</strong></span>
        <span>A receber <strong>{formatBRL(totals.pending)}</strong></span>
        {#if totals.overdue}<span>Em atraso <strong class="neg">{formatBRL(totals.overdue)}</strong></span>{/if}
      </div>
    </div>
  {/if}
{/if}

<style>
  .toolbar { display: flex; flex-wrap: wrap; gap: 0.6rem; align-items: center; margin-bottom: 1rem; }
  .search {
    flex: 1; min-width: 220px; display: flex; align-items: center; gap: 0.5rem;
    background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius); padding: 0 0.65rem;
    color: var(--text-muted);
  }
  .search:focus-within { outline: 2px solid var(--accent); }
  .search input { border: none; padding: 0.5rem 0; background: transparent; }
  .search input:focus { outline: none; }
  .sel { width: auto; max-width: 15rem; }
  .list { padding: 0; overflow: hidden; }
  .cols { display: grid; grid-template-columns: minmax(0, 2.4fr) 5.5rem 7.5rem 7.5rem 10.5rem 7rem; gap: 0.75rem; align-items: center; padding: 0.6rem 1rem; }
  .head { font-size: 0.78rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.04em; border-bottom: 1px solid var(--border); background: var(--surface-2); padding-top: 0.55rem; padding-bottom: 0.55rem; }
  ul { list-style: none; margin: 0; padding: 0; }
  li { border-bottom: 1px solid var(--border); }
  li:last-child { border-bottom: none; }
  .body { width: 100%; border: none; border-radius: 0; background: transparent; text-align: left; font: inherit; color: inherit; }
  .body:hover { background: var(--surface-2); }
  .body:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; }
  .who { display: flex; flex-direction: column; min-width: 0; }
  .who > * { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .who .muted { font-size: 0.85rem; }
  .kind { display: flex; flex-direction: column; font-size: 0.9rem; }
  .prog { font-size: 0.78rem; }
  .r { text-align: right; }
  .num { font-variant-numeric: tabular-nums; display: flex; flex-direction: column; align-items: flex-end; }
  .due { font-variant-numeric: tabular-nums; font-size: 0.9rem; }
  .pos { color: var(--success); }
  .neg { color: var(--danger); }
  .late { color: var(--danger); font-weight: 600; font-size: 0.8rem; white-space: nowrap; }
  .due .late { font-size: 0.9rem; }
  .foot { display: flex; gap: 1.5rem; justify-content: flex-end; align-items: center; padding: 0.7rem 1rem; border-top: 1px solid var(--border); background: var(--surface-2); font-size: 0.9rem; flex-wrap: wrap; }
  .foot .count { margin-right: auto; }
  .foot strong { font-variant-numeric: tabular-nums; }
  .none { padding: 1rem; margin: 0; }
</style>
