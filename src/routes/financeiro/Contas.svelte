<script lang="ts">
  import { untrack } from "svelte";
  import { api, errorMessage, type Account } from "../../lib/api";
  import Icon from "../../lib/components/Icon.svelte";
  import { fin } from "../../lib/finance-state.svelte";
  import { formatBRL } from "../../lib/format";
  import { router } from "../../lib/router.svelte";
  import { toast } from "../../lib/toast.svelte";
  import { ui } from "../../lib/ui.svelte";

  let { onedit }: { onedit: (a: Account) => void } = $props();

  let accounts = $state<Account[]>([]);
  let showArchived = $state(false);
  let loading = $state(true);

  async function load() {
    try {
      accounts = await api.finance.accounts(true);
    } catch (e) {
      toast(errorMessage(e), "error");
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    void ui.dataVersion;
    untrack(load);
  });

  const active = $derived(accounts.filter((a) => !a.archived));
  const archived = $derived(accounts.filter((a) => a.archived));
  const shown = $derived(showArchived ? accounts : active);
  const total = $derived(active.reduce((s, a) => s + a.balance.current, 0));
  const projected = $derived(active.reduce((s, a) => s + a.balance.projected, 0));

  function viewLedger(a: Account) {
    fin.clearFilters();
    fin.accountId = a.id;
    fin.period = { ...fin.period, scope: "tudo" };
    router.go("financeiro");
  }
</script>

{#if !loading}
  <div class="card total">
    <div>
      <span class="label">Saldo consolidado</span>
      <strong class={total < 0 ? "neg" : ""}>{formatBRL(total)}</strong>
    </div>
    <div>
      <span class="label">Projetado</span>
      <span class="proj">{formatBRL(projected)}</span>
      <span class="muted small">incluindo valores a receber e a pagar</span>
    </div>
    {#if archived.length}
      <label class="toggle"><input type="checkbox" bind:checked={showArchived} /> Mostrar arquivadas ({archived.length})</label>
    {/if}
  </div>

  <div class="grid">
    {#each shown as a (a.id)}
      <div class={["card", "acct", { archived: a.archived }]}>
        <div class="top">
          <span class="ico"><Icon name="wallet" size={18} /></span>
          <div class="name">
            <strong>{a.name}</strong>
            <span class="muted small">{a.kind === "cash" ? "Caixa" : "Conta bancária"}{a.archived ? " · arquivada" : ""}</span>
          </div>
        </div>
        <div class="bal">
          <span class="label">Saldo atual</span>
          <strong class={a.balance.current < 0 ? "neg" : ""}>{formatBRL(a.balance.current)}</strong>
        </div>
        <dl>
          <dt>A receber</dt><dd class={{ pos: a.balance.income_pending > 0 }}>{formatBRL(a.balance.income_pending)}</dd>
          <dt>A pagar</dt><dd class={{ neg: a.balance.expense_pending > 0 }}>{formatBRL(a.balance.expense_pending)}</dd>
          <dt>Projetado</dt><dd>{formatBRL(a.balance.projected)}</dd>
          <dt>Saldo inicial</dt><dd class="muted">{formatBRL(a.opening_balance)}</dd>
        </dl>
        <div class="actions">
          <button class="ghost" onclick={() => viewLedger(a)} disabled={a.tx_count === 0}>
            {a.tx_count} lançamento{a.tx_count === 1 ? "" : "s"} →
          </button>
          <button onclick={() => onedit(a)} aria-label={`Editar conta ${a.name}`}>Editar</button>
        </div>
      </div>
    {/each}
  </div>
{/if}

<style>
  .total { display: flex; gap: 2.5rem; align-items: flex-end; padding: 1rem 1.2rem; margin-bottom: 1rem; flex-wrap: wrap; }
  .total > div { display: grid; gap: 0.1rem; }
  .total strong { font-size: 1.6rem; font-variant-numeric: tabular-nums; }
  .proj { font-size: 1.15rem; font-weight: 600; font-variant-numeric: tabular-nums; }
  .label { font-size: 0.78rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.04em; }
  .small { font-size: 0.8rem; }
  .toggle { margin-left: auto; display: flex; gap: 0.4rem; align-items: center; font-weight: 400; cursor: pointer; }
  .toggle input { width: auto; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(270px, 1fr)); gap: 1rem; }
  .acct { display: grid; gap: 0.8rem; padding: 1rem; align-content: start; }
  .acct.archived { opacity: 0.65; }
  .top { display: flex; gap: 0.6rem; align-items: center; }
  .ico { display: grid; place-items: center; width: 2.1rem; height: 2.1rem; border-radius: 8px; background: var(--surface-2); color: var(--accent); flex: none; }
  .name { display: grid; min-width: 0; }
  .name strong { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .bal { display: grid; }
  .bal strong { font-size: 1.4rem; font-variant-numeric: tabular-nums; }
  dl { display: grid; grid-template-columns: 1fr auto; gap: 0.2rem 1rem; margin: 0; font-size: 0.88rem; }
  dt { color: var(--text-muted); }
  dd { margin: 0; text-align: right; font-variant-numeric: tabular-nums; }
  .pos { color: var(--success); }
  .neg { color: var(--danger); }
  .actions { display: flex; justify-content: space-between; gap: 0.5rem; border-top: 1px solid var(--border); padding-top: 0.7rem; }
  .actions .ghost { color: var(--accent); padding-left: 0; }
</style>
