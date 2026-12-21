<script lang="ts">
  import { api, errorMessage, type Client, type ClientListItem, type PersonKind } from "../lib/api";
  import Badge from "../lib/components/Badge.svelte";
  import ClientForm from "../lib/components/ClientForm.svelte";
  import EmptyState from "../lib/components/EmptyState.svelte";
  import Icon from "../lib/components/Icon.svelte";
  import { formatDoc, maskPhone } from "../lib/documents";
  import { router } from "../lib/router.svelte";
  import { toast } from "../lib/toast.svelte";
  import { ui } from "../lib/ui.svelte";

  let query = $state("");
  let kind = $state<PersonKind | null>(null);
  let archived = $state(false);
  let rows = $state<ClientListItem[]>([]);
  let loading = $state(true);
  let formOpen = $state(false);
  let dbEmpty = $state(false);
  let seeding = $state(false);
  let searchEl = $state<HTMLInputElement>();

  async function load() {
    try {
      rows = await api.clients.list({ query, kind, archived });
      if (!rows.length && !query && !kind && !archived) dbEmpty = !(await api.dev.hasData());
      else dbEmpty = false;
    } catch (e) {
      toast(errorMessage(e), "error");
    } finally {
      loading = false;
    }
  }

  // Recarrega quando filtros mudam (com debounce na busca).
  $effect(() => {
    void kind;
    void archived;
    const t = setTimeout(load, query ? 150 : 0);
    void query;
    return () => clearTimeout(t);
  });

  // Ctrl+N / paleta → novo cliente
  $effect(() => {
    const r = ui.newRequest;
    if (r && r.section === "clientes") {
      ui.newRequest = null; // consome o pedido
      formOpen = true;
    }
  });

  function onsaved(c: Client) {
    router.go("clientes", c.id);
  }

  async function seed() {
    seeding = true;
    try {
      const r = await api.dev.seed();
      toast(`Dados de exemplo carregados: ${r.clients} clientes, ${r.cases} processos, ${r.tasks} tarefas.`);
      await load();
    } catch (e) {
      toast(errorMessage(e), "error");
    } finally {
      seeding = false;
    }
  }

  function onPageKey(e: KeyboardEvent) {
    const t = e.target as HTMLElement;
    if (e.key === "/" && !["INPUT", "TEXTAREA", "SELECT"].includes(t.tagName)) {
      e.preventDefault();
      searchEl?.focus();
    }
  }

  const filters: { label: string; value: PersonKind | null }[] = [
    { label: "Todos", value: null },
    { label: "Pessoa Física", value: "PF" },
    { label: "Pessoa Jurídica", value: "PJ" },
  ];
</script>

<svelte:window onkeydown={onPageKey} />

<div class="page">
  <div class="page-head">
    <div>
      <h1>Clientes</h1>
      <p class="muted">Pessoas físicas e jurídicas atendidas pelo escritório.</p>
    </div>
    <button class="primary" onclick={() => (formOpen = true)} aria-keyshortcuts="Control+N">
      <Icon name="plus" size={16} />Novo cliente
    </button>
  </div>

  {#if dbEmpty}
    <div class="card">
      <EmptyState icon="users" title="Nenhum cliente ainda"
        text="Cadastre seu primeiro cliente para começar a vincular processos, tarefas e honorários."
        action="Novo cliente" onaction={() => (formOpen = true)} />
      <p class="demo muted">
        Quer só conhecer o aplicativo?
        <button class="ghost link" onclick={seed} disabled={seeding}>
          {seeding ? "Carregando…" : "Carregar dados de exemplo"}
        </button>
      </p>
    </div>
  {:else}
    <div class="toolbar">
      <div class="search">
        <Icon name="search" size={16} />
        <input bind:this={searchEl} bind:value={query} type="search" placeholder="Buscar por nome, CPF/CNPJ, e-mail, cidade…"
          aria-label="Buscar clientes" />
        <kbd aria-hidden="true">/</kbd>
      </div>
      <div class="chips" role="group" aria-label="Tipo de pessoa">
        {#each filters as fl (fl.label)}
          <button class={{ chip: true, on: kind === fl.value }} aria-pressed={kind === fl.value}
            onclick={() => (kind = fl.value)}>{fl.label}</button>
        {/each}
      </div>
      <label class="toggle">
        <input type="checkbox" bind:checked={archived} /> Arquivados
      </label>
    </div>

    <div class="card table-card">
      {#if loading}
        <p class="muted pad">Carregando…</p>
      {:else if rows.length === 0}
        <p class="muted pad">
          {archived ? "Nenhum cliente arquivado." : "Nenhum cliente encontrado com esses filtros."}
        </p>
      {:else}
        <table>
          <thead>
            <tr>
              <th>Cliente</th>
              <th>Contato</th>
              <th>Cidade</th>
              <th class="num">Processos ativos</th>
              <th class="num">Tarefas abertas</th>
            </tr>
          </thead>
          <tbody>
            {#each rows as c (c.id)}
              <tr onclick={() => router.go("clientes", c.id)}>
                <td>
                  <a href={`#/clientes/${c.id}`} class="name">{c.name}</a>
                  <div class="sub muted">
                    <Badge label={c.kind} />
                    {formatDoc(c.cpf_cnpj) || "sem documento"}
                  </div>
                </td>
                <td>
                  <div>{c.email ?? ""}</div>
                  <div class="sub muted">{maskPhone(c.phone ?? "")}</div>
                </td>
                <td>{c.city ?? ""}{c.state ? ` / ${c.state}` : ""}</td>
                <td class="num">{c.active_cases || "—"}</td>
                <td class="num">{c.open_tasks || "—"}</td>
              </tr>
            {/each}
          </tbody>
        </table>
        <p class="count muted">{rows.length} {rows.length === 1 ? "cliente" : "clientes"}</p>
      {/if}
    </div>
  {/if}
</div>

<ClientForm bind:open={formOpen} {onsaved} />

<style>
  .toolbar { display: flex; flex-wrap: wrap; gap: 0.75rem; align-items: center; margin-bottom: 0.9rem; }
  .search {
    flex: 1; min-width: 260px; display: flex; align-items: center; gap: 0.5rem;
    background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius); padding: 0 0.65rem;
    color: var(--text-muted);
  }
  .search:focus-within { outline: 2px solid var(--accent); }
  .search input { border: none; padding: 0.5rem 0; background: transparent; }
  .search input:focus { outline: none; }
  .chips { display: flex; gap: 0.35rem; }
  .chip { padding: 0.35rem 0.75rem; border-radius: 999px; font-size: 0.9rem; }
  .chip.on { background: var(--accent); color: var(--accent-fg); border-color: transparent; }
  .toggle { display: flex; align-items: center; gap: 0.4rem; font-weight: 400; cursor: pointer; }
  .toggle input { width: auto; }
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
  .name { color: var(--text); font-weight: 600; text-decoration: none; }
  .name:hover { color: var(--accent); }
  .sub { font-size: 0.85rem; display: flex; gap: 0.4rem; align-items: center; margin-top: 0.1rem; }
  .num { text-align: right; font-variant-numeric: tabular-nums; }
  .count { font-size: 0.85rem; padding: 0.6rem 1rem; margin: 0; }
  .demo { text-align: center; margin: -1.5rem 0 1rem; font-size: 0.92rem; }
  .link { color: var(--accent); padding: 0.2rem 0.3rem; text-decoration: underline; }
</style>
