<script lang="ts">
  import { untrack } from "svelte";
  import { api, errorMessage, type Account, type Category, type Ledger, type Summary, type Transaction } from "../../lib/api";
  import Badge from "../../lib/components/Badge.svelte";
  import EmptyState from "../../lib/components/EmptyState.svelte";
  import Icon from "../../lib/components/Icon.svelte";
  import PeriodBar from "../../lib/components/PeriodBar.svelte";
  import { formatCaseNumber } from "../../lib/documents";
  import { isOverdue, isSettled, periodRange, settledStatus, signed } from "../../lib/finance";
  import { fin } from "../../lib/finance-state.svelte";
  import { formatBRL, formatDate, todayISO } from "../../lib/format";
  import { router } from "../../lib/router.svelte";
  import { toast } from "../../lib/toast.svelte";
  import { ui } from "../../lib/ui.svelte";

  let { onedit, onnew }: { onedit: (t: Transaction) => void; onnew: () => void } = $props();

  let ledger = $state<Ledger | null>(null);
  let summary = $state<Summary | null>(null);
  let accounts = $state<Account[]>([]);
  let categories = $state<Category[]>([]);
  let hasAny = $state(true);
  let loading = $state(true);
  let searchEl = $state<HTMLInputElement>();
  const today = todayISO();

  async function load() {
    try {
      const range = periodRange(fin.period);
      const [l, s, a, c] = await Promise.all([
        api.finance.ledger({
          ...range,
          query: fin.query.trim() || null,
          direction: fin.direction,
          status: fin.status,
          account_id: fin.accountId,
          category: fin.category,
        }),
        api.finance.summary(range),
        api.finance.accounts(true),
        api.finance.categories(),
      ]);
      ledger = l;
      summary = s;
      accounts = a;
      categories = c;
      hasAny = l.items.length > 0 || a.some((x) => x.tx_count > 0);
    } catch (e) {
      toast(errorMessage(e), "error");
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    void [fin.period, fin.direction, fin.status, fin.accountId, fin.category, ui.dataVersion];
    const q = fin.query;
    const t = setTimeout(() => untrack(load), q ? 150 : 0);
    return () => clearTimeout(t);
  });

  const cats = $derived(categories.filter((c) => !fin.direction || c.direction === fin.direction));

  async function toggleSettled(t: Transaction) {
    const settle = !isSettled(t.status);
    const prev = t.status;
    t.status = settle ? settledStatus(t.direction) : "Previsto"; // otimista
    try {
      await api.finance.setSettled(t.id, settle);
      toast(settle ? `${t.direction === "in" ? "Recebimento" : "Pagamento"} de ${formatBRL(t.amount_cents)} confirmado.` : "Voltou para previsto.");
      ui.dataChanged();
    } catch (e) {
      t.status = prev;
      toast(errorMessage(e), "error");
    }
  }

  function rowKeys(t: Transaction) {
    return (e: KeyboardEvent) => {
      if (e.key === " ") {
        e.preventDefault();
        toggleSettled(t);
      } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
        e.preventDefault();
        const rows = [...document.querySelectorAll<HTMLElement>(".ledger .body")];
        const i = rows.indexOf(e.currentTarget as HTMLElement);
        rows[Math.max(0, Math.min(rows.length - 1, i + (e.key === "ArrowDown" ? 1 : -1)))]?.focus();
      }
    };
  }

  // ↓ ou Enter na busca leva ao primeiro lançamento
  function searchKeys(e: KeyboardEvent) {
    if (e.key !== "ArrowDown" && e.key !== "Enter") return;
    const first = document.querySelector<HTMLElement>(".ledger .body");
    if (first) {
      e.preventDefault();
      first.focus();
    }
  }

  function onPageKey(e: KeyboardEvent) {
    const t = e.target as HTMLElement;
    if (e.key === "/" && !["INPUT", "TEXTAREA", "SELECT"].includes(t.tagName) && !document.querySelector("[aria-modal=true]")) {
      e.preventDefault();
      searchEl?.focus();
    }
  }
</script>

<svelte:window onkeydown={onPageKey} />

{#if !loading && !hasAny}
  <div class="card">
    <EmptyState icon="wallet" title="Nenhum lançamento ainda"
      text="Registre honorários, custas e despesas do escritório. A conta “Caixa” e as categorias básicas já estão prontas."
      action="Novo lançamento" onaction={onnew} />
  </div>
{:else}
  <PeriodBar />

  {#if summary}
    <div class="cards">
      <div class="card stat">
        <span class="label">Receitas</span>
        <strong class={{ pos: summary.income > 0 }}>{formatBRL(summary.income)}</strong>
        <span class="sub muted">
          {summary.income_pending ? `+ ${formatBRL(summary.income_pending)} a receber` : "nada a receber"}
        </span>
        {#if summary.income_overdue}<span class="sub late">{formatBRL(summary.income_overdue)} em atraso</span>{/if}
      </div>
      <div class="card stat">
        <span class="label">Despesas</span>
        <strong class={{ neg: summary.expense > 0 }}>{formatBRL(summary.expense)}</strong>
        <span class="sub muted">
          {summary.expense_pending ? `+ ${formatBRL(summary.expense_pending)} a pagar` : "nada a pagar"}
        </span>
        {#if summary.expense_overdue}<span class="sub late">{formatBRL(summary.expense_overdue)} vencido</span>{/if}
      </div>
      <div class="card stat">
        <span class="label">Saldo do período</span>
        <strong class={summary.balance < 0 ? "neg" : ""}>{formatBRL(summary.balance)}</strong>
        <span class="sub muted">
          Projetado: {formatBRL(summary.balance + summary.income_pending - summary.expense_pending)}
        </span>
      </div>
      <div class="card stat">
        <span class="label">Honorários recebidos</span>
        <strong>{formatBRL(summary.fees)}</strong>
        <span class="sub muted">
          {summary.income ? `${Math.round((summary.fees / summary.income) * 100)}% das receitas` : "—"}
        </span>
      </div>
    </div>
  {/if}

  <div class="toolbar">
    <div class="search">
      <Icon name="search" size={16} />
      <input bind:this={searchEl} bind:value={fin.query} type="search" onkeydown={searchKeys} placeholder="Buscar lançamentos…" title="Busca em descrição, categoria e cliente"
        aria-label="Buscar lançamentos" />
      <kbd aria-hidden="true">/</kbd>
    </div>
    <select bind:value={fin.direction} aria-label="Tipo" class="sel">
      <option value={null}>Receitas e despesas</option>
      <option value="in">Só receitas</option>
      <option value="out">Só despesas</option>
    </select>
    <select bind:value={fin.status} aria-label="Situação" class="sel">
      <option value={null}>Todas as situações</option>
      <option value="Previsto">Previstos</option>
      <option value="Realizado">Realizados</option>
      <option value="Atrasado">Em atraso</option>
    </select>
    <select bind:value={fin.category} aria-label="Categoria" class="sel">
      <option value={null}>Todas as categorias</option>
      {#each cats as c (c.id)}<option value={c.name}>{c.name}</option>{/each}
    </select>
    {#if accounts.length > 1}
      <select bind:value={fin.accountId} aria-label="Conta" class="sel">
        <option value={null}>Todas as contas</option>
        {#each accounts as a (a.id)}<option value={a.id}>{a.name}{a.archived ? " (arquivada)" : ""}</option>{/each}
      </select>
    {/if}
  </div>

  {#if loading}
    <p class="muted">Carregando…</p>
  {:else if ledger && ledger.items.length === 0}
    <div class="card"><p class="muted none">Nenhum lançamento neste período{fin.filtered ? " com esses filtros" : ""}.
      {#if fin.filtered}<button class="linkish" onclick={() => fin.clearFilters()}>Limpar filtros</button>{/if}</p></div>
  {:else if ledger}
    <div class="card ledger">
      <div class="head" aria-hidden="true">
        <div class="cols"><span>Data</span><span>Descrição</span><span>Cliente / processo</span><span>Situação</span><span class="r">Valor</span></div>
        <span></span>
      </div>
      <ul>
        {#each ledger.items as t (t.id)}
          <li class={{ overdue: isOverdue(t, today) }}>
            <button class="body" onclick={() => onedit(t)} onkeydown={rowKeys(t)}
              aria-label={`${t.direction === "in" ? "Receita" : "Despesa"} ${t.category}, ${formatBRL(t.amount_cents)}, ${formatDate(t.date)}, ${t.status}`}>
              <span class="date">{formatDate(t.date)}</span>
              <span class="desc">
                <span class="cat">{t.category}</span>
                {#if t.description}<span class="muted">{t.description}</span>{/if}
                {#if accounts.length > 1 || t.nfse_number}
                  <span class="acc muted">{accounts.length > 1 ? t.account_name : ""}{accounts.length > 1 && t.nfse_number ? " · " : ""}{t.nfse_number ? `NFS-e ${t.nfse_number}` : ""}</span>
                {/if}
              </span>
              <span class="link">
                {#if t.client_name}<span>{t.client_name}</span>{/if}
                {#if t.case_number}<span class="muted mono">{formatCaseNumber(t.case_number)}</span>{/if}
                {#if !t.client_name && !t.case_number}<span class="muted">—</span>{/if}
              </span>
              <span class="status">
                {#if isOverdue(t, today)}<Badge label={t.direction === "in" ? "Em atraso" : "Vencido"} tone="red" />
                {:else}<Badge label={t.status} />{/if}
              </span>
              <span class={["amount", t.direction === "in" ? "pos" : "neg"]}>{formatBRL(signed(t))}</span>
            </button>
            <span class="act">
              {#if t.direction === "in" && t.client_id && isOverdue(t, today)}
                <button class="ghost wa" onclick={() => api.whatsapp.charge(t.id).catch((e) => toast(errorMessage(e), "error"))}
                  title="Cobrar pelo WhatsApp (mensagem pronta)" aria-label={`Cobrar ${t.client_name} pelo WhatsApp`}>
                  <Icon name="chat" size={15} />
                </button>
              {/if}
              {#if !isSettled(t.status)}
                <button class="ghost settle" onclick={() => toggleSettled(t)} title="Espaço"
                  aria-label={`Marcar como ${settledStatus(t.direction).toLowerCase()}`}>
                  <Icon name="check" size={14} />{t.direction === "in" ? "Receber" : "Pagar"}
                </button>
              {/if}
            </span>
          </li>
        {/each}
      </ul>
      <div class="foot">
        <span class="muted count">{ledger.totals.count} lançamento{ledger.totals.count === 1 ? "" : "s"}
          {#if fin.filtered}(filtrados) · <button class="linkish" onclick={() => fin.clearFilters()}>Limpar filtros</button>{/if}</span>
        <span>Receitas <strong class={{ pos: ledger.totals.income > 0 }}>{formatBRL(ledger.totals.income)}</strong></span>
        <span>Despesas <strong class={{ neg: ledger.totals.expense > 0 }}>{formatBRL(ledger.totals.expense)}</strong></span>
        <span>Resultado <strong class={ledger.totals.net < 0 ? "neg" : ""}>{formatBRL(ledger.totals.net)}</strong></span>
      </div>
    </div>
    <p class="muted hint">
      <kbd>/</kbd> busca · <kbd>↑</kbd><kbd>↓</kbd> navega · <kbd>Enter</kbd> abre · <kbd>Espaço</kbd> dá baixa · <kbd>[</kbd><kbd>]</kbd> muda o período ·
      <button class="linkish" onclick={() => router.go("financeiro", "resultados")}>Resultado por cliente →</button>
    </p>
  {/if}
{/if}

<style>
  .cards { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 0.8rem; margin-bottom: 1rem; }
  .stat { display: grid; gap: 0.15rem; padding: 0.85rem 1rem; align-content: start; }
  .stat .label { font-size: 0.8rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.04em; }
  .stat strong { font-size: 1.35rem; font-variant-numeric: tabular-nums; }
  .stat .sub { font-size: 0.82rem; }
  .pos { color: var(--success); }
  .neg { color: var(--danger); }
  .late { color: var(--danger); font-weight: 600; }

  .toolbar { display: flex; flex-wrap: wrap; gap: 0.6rem; align-items: center; margin-bottom: 1rem; }
  .search {
    flex: 1; min-width: 220px; display: flex; align-items: center; gap: 0.5rem;
    background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius); padding: 0 0.65rem;
    color: var(--text-muted);
  }
  .search:focus-within { outline: 2px solid var(--accent); }
  .search input { border: none; padding: 0.5rem 0; background: transparent; }
  .search input:focus { outline: none; }
  .sel { width: auto; max-width: 13rem; }

  .ledger { padding: 0; overflow: hidden; }
  .cols, .body { display: grid; grid-template-columns: 6.2rem minmax(0, 2.2fr) minmax(0, 1.4fr) 6.5rem 8.5rem; gap: 0.75rem; align-items: center; }
  .head { display: grid; grid-template-columns: 1fr 8.5rem; font-size: 0.78rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.04em; border-bottom: 1px solid var(--border); background: var(--surface-2); }
  .cols { padding: 0.55rem 0 0.55rem 1rem; }
  .r { text-align: right; }
  ul { list-style: none; margin: 0; padding: 0; }
  li { display: grid; grid-template-columns: 1fr 8.5rem; align-items: center; border-bottom: 1px solid var(--border); }
  li:last-child { border-bottom: none; }
  li.overdue { box-shadow: inset 3px 0 0 var(--danger); }
  .body { border: none; border-radius: 0; background: transparent; text-align: left; padding: 0.6rem 0 0.6rem 1rem; width: 100%; font: inherit; color: inherit; }
  li:hover { background: var(--surface-2); }
  .body:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; }
  .date { font-variant-numeric: tabular-nums; font-size: 0.9rem; }
  li.overdue .date { color: var(--danger); font-weight: 600; }
  .desc { display: flex; flex-direction: column; min-width: 0; }
  .desc > span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .desc .muted { font-size: 0.85rem; }
  .cat { font-weight: 550; }
  .acc { font-size: 0.78rem !important; }
  .link { font-size: 0.88rem; display: flex; flex-direction: column; min-width: 0; }
  .link > span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .link .mono { font-size: 0.8rem; font-variant-numeric: tabular-nums; }
  .amount { text-align: right; font-variant-numeric: tabular-nums; font-weight: 600; }
  .act { display: flex; justify-content: flex-end; align-items: center; padding-right: 0.5rem; }
  .wa { padding: 0.25rem 0.4rem; color: #128c7e; }
  .settle { font-size: 0.82rem; padding: 0.25rem 0.55rem; gap: 0.3rem; color: var(--accent); }
  .foot { display: flex; gap: 1.5rem; justify-content: flex-end; align-items: center; padding: 0.7rem 1rem; border-top: 1px solid var(--border); background: var(--surface-2); font-size: 0.9rem; flex-wrap: wrap; }
  .foot .count { margin-right: auto; }
  .foot strong { font-variant-numeric: tabular-nums; }
  .none { padding: 1rem; margin: 0; }
  .hint { font-size: 0.82rem; margin: 0.5rem 0 0; }
  .hint kbd { margin: 0 0.1rem; }
  .linkish { border: none; background: none; padding: 0; color: var(--accent); font-size: inherit; cursor: pointer; }
  .linkish:hover { text-decoration: underline; background: none; }

  @media (max-width: 1050px) {
    .cards { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    .cols, .body { grid-template-columns: 5.8rem minmax(0, 2fr) minmax(0, 1fr) 6rem 7.5rem; }
  }
</style>
