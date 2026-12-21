<script lang="ts">
  import { api, errorMessage, type Case, type CaseListItem, type Lawyer } from "../lib/api";
  import Badge from "../lib/components/Badge.svelte";
  import CaseForm from "../lib/components/CaseForm.svelte";
  import EmptyState from "../lib/components/EmptyState.svelte";
  import Icon from "../lib/components/Icon.svelte";
  import { formatCaseNumber } from "../lib/documents";
  import { formatBRL, formatDate, relativeDays } from "../lib/format";
  import { AREAS, CASE_STATUSES, areaLabel } from "../lib/legal";
  import { router } from "../lib/router.svelte";
  import { toast } from "../lib/toast.svelte";
  import { ui } from "../lib/ui.svelte";

  let query = $state("");
  let status = $state<string | null>(null);
  let area = $state<string | null>(null);
  let lawyerId = $state<number | null>(null);
  let rows = $state<CaseListItem[]>([]);
  let lawyers = $state<Lawyer[]>([]);
  let loading = $state(true);
  let formOpen = $state(false);
  let total = $state<number | null>(null);
  let searchEl = $state<HTMLInputElement>();

  api.lawyers.list().then((l) => (lawyers = l)).catch(() => {});

  async function load() {
    try {
      rows = await api.cases.list({ query, status, area, lawyer_id: lawyerId });
      // Total sem filtros decide entre a tela vazia (primeiro uso) e "nada encontrado".
      if (!query && !status && !area && !lawyerId) total = rows.length;
    } catch (e) {
      toast(errorMessage(e), "error");
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    void status;
    void area;
    void lawyerId;
    const t = setTimeout(load, query ? 150 : 0);
    return () => clearTimeout(t);
  });

  $effect(() => {
    const r = ui.newRequest;
    if (r && r.section === "processos") {
      ui.newRequest = null;
      formOpen = true;
    }
  });

  function onPageKey(e: KeyboardEvent) {
    const t = e.target as HTMLElement;
    if (e.key === "/" && !["INPUT", "TEXTAREA", "SELECT"].includes(t.tagName)) {
      e.preventDefault();
      searchEl?.focus();
    }
  }

  const filtered = $derived(!!(query || status || area || lawyerId));
</script>

<svelte:window onkeydown={onPageKey} />

<div class="page">
  <div class="page-head">
    <div>
      <h1>Processos</h1>
      <p class="muted">Acompanhe processos, andamentos e prazos.</p>
    </div>
    <button class="primary" onclick={() => (formOpen = true)} aria-keyshortcuts="Control+N">
      <Icon name="plus" size={16} />Novo processo
    </button>
  </div>

  {#if !loading && total === 0}
    <div class="card">
      <EmptyState icon="scale" title="Nenhum processo cadastrado"
        text="Cadastre um processo com o número CNJ e acompanhe os andamentos em uma linha do tempo."
        action="Novo processo" onaction={() => (formOpen = true)} />
    </div>
  {:else}
    <div class="toolbar">
      <div class="search">
        <Icon name="search" size={16} />
        <input bind:this={searchEl} bind:value={query} type="search"
          placeholder="Buscar por nº CNJ, cliente, parte contrária, vara…" aria-label="Buscar processos" />
        <kbd aria-hidden="true">/</kbd>
      </div>
      <select bind:value={area} aria-label="Área" class="sel">
        <option value={null}>Todas as áreas</option>
        {#each AREAS as a (a)}<option value={a}>{areaLabel(a)}</option>{/each}
      </select>
      {#if lawyers.length}
        <select bind:value={lawyerId} aria-label="Advogado" class="sel">
          <option value={null}>Todos os advogados</option>
          {#each lawyers as l (l.id)}<option value={l.id}>{l.name}</option>{/each}
        </select>
      {/if}
    </div>
    <div class="chips" role="group" aria-label="Status">
      {#each [null, ...CASE_STATUSES] as s (s ?? "all")}
        <button class={{ chip: true, on: status === s }} aria-pressed={status === s} onclick={() => (status = s)}>
          {s ?? "Todos"}
        </button>
      {/each}
    </div>

    <div class="card table-card">
      {#if loading}
        <p class="muted pad">Carregando…</p>
      {:else if rows.length === 0}
        <p class="muted pad">Nenhum processo encontrado{filtered ? " com esses filtros" : ""}.</p>
      {:else}
        <table>
          <thead>
            <tr>
              <th>Processo</th>
              <th>Área</th>
              <th>Parte contrária</th>
              <th>Último andamento</th>
              <th class="num">Valor da causa</th>
              <th>Status</th>
            </tr>
          </thead>
          <tbody>
            {#each rows as k (k.id)}
              <tr onclick={() => router.go("processos", k.id)}>
                <td>
                  <a href={`#/processos/${k.id}`} class="num-link mono">{k.number ? formatCaseNumber(k.number) : k.kind === "Judicial" ? "Sem número" : "Extrajudicial"}</a>
                  <div class="sub muted">{k.client_name}{k.lawyer_name ? ` · ${k.lawyer_name}` : ""}</div>
                </td>
                <td>{k.area}{#if k.kind === "Extrajudicial"}<span class="muted small">{" "}· extrajudicial</span>{/if}</td>
                <td class="opp">{k.opposing_party ?? "—"}</td>
                <td>
                  {#if k.last_event_date}
                    {formatDate(k.last_event_date)}<div class="sub muted">{relativeDays(k.last_event_date)}</div>
                  {:else}<span class="muted">—</span>{/if}
                </td>
                <td class="num">{k.value_claim ? formatBRL(k.value_claim) : "—"}</td>
                <td><Badge label={k.status} /></td>
              </tr>
            {/each}
          </tbody>
        </table>
        <p class="count muted">{rows.length} {rows.length === 1 ? "processo" : "processos"}</p>
      {/if}
    </div>
  {/if}
</div>

<CaseForm bind:open={formOpen} onsaved={(c: Case) => router.go("processos", c.id)} />

<style>
  .toolbar { display: flex; flex-wrap: wrap; gap: 0.75rem; align-items: center; margin-bottom: 0.6rem; }
  .search {
    flex: 1; min-width: 260px; display: flex; align-items: center; gap: 0.5rem;
    background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius); padding: 0 0.65rem;
    color: var(--text-muted);
  }
  .search:focus-within { outline: 2px solid var(--accent); }
  .search input { border: none; padding: 0.5rem 0; background: transparent; }
  .search input:focus { outline: none; }
  .sel { width: auto; min-width: 11rem; }
  .chips { display: flex; gap: 0.35rem; margin-bottom: 0.9rem; flex-wrap: wrap; }
  .chip { padding: 0.3rem 0.75rem; border-radius: 999px; font-size: 0.88rem; }
  .chip.on { background: var(--accent); color: var(--accent-fg); border-color: transparent; }
  .table-card { padding: 0; overflow: hidden; }
  .pad { padding: 1.25rem; margin: 0; }
  table { width: 100%; border-collapse: collapse; }
  th {
    text-align: left; font-size: 0.78rem; text-transform: uppercase; letter-spacing: 0.04em;
    color: var(--text-muted); font-weight: 600; padding: 0.65rem 1rem; border-bottom: 1px solid var(--border);
    background: var(--surface-2);
  }
  td { padding: 0.65rem 1rem; border-bottom: 1px solid var(--border); vertical-align: top; }
  tbody tr { cursor: pointer; }
  tbody tr:hover { background: var(--surface-2); }
  .num-link { color: var(--text); font-weight: 600; text-decoration: none; }
  .num-link:hover { color: var(--accent); }
  .mono { font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; font-size: 0.9rem; }
  .sub { font-size: 0.85rem; margin-top: 0.1rem; }
  .opp { max-width: 16rem; }
  .num { text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .count { font-size: 0.85rem; padding: 0.6rem 1rem; margin: 0; }
</style>
