<script lang="ts">
  // Andamentos: publicações do DJEN (CNJ) dos advogados cadastrados, salvas no computador.
  import { listen } from "@tauri-apps/api/event";
  import { api, errorMessage, inTauri, type Lawyer, type Publication, type SyncResult } from "../lib/api";
  import Badge from "../lib/components/Badge.svelte";
  import DateInput from "../lib/components/DateInput.svelte";
  import EmptyState from "../lib/components/EmptyState.svelte";
  import Icon from "../lib/components/Icon.svelte";
  import PublicationTaskForm from "../lib/components/PublicationTaskForm.svelte";
  import PublicationView from "../lib/components/PublicationView.svelte";
  import { formatCaseNumber } from "../lib/documents";
  import { formatDate, todayISO } from "../lib/format";
  import { router } from "../lib/router.svelte";
  import { toast } from "../lib/toast.svelte";
  import { ui } from "../lib/ui.svelte";

  const today = todayISO();
  const monthAgo = (() => {
    const d = new Date();
    d.setDate(d.getDate() - 30);
    return todayISO(d);
  })();

  let dateFrom = $state(sessionStorage.getItem("lawcrm.pub.from") ?? monthAgo);
  let dateTo = $state(sessionStorage.getItem("lawcrm.pub.to") ?? today);
  let fromErr = $state("");
  let toErr = $state("");
  let lawyerId = $state<number | null>(null);
  let query = $state("");
  let onlyUnread = $state(false);
  let pubs = $state<Publication[]>([]);
  let lawyers = $state<Lawyer[]>([]);
  let loading = $state(true);
  let fetching = $state(false);
  let lastSync = $state<string | null>(null);
  let searchEl = $state<HTMLInputElement>();

  let viewOpen = $state(false);
  let viewing = $state<Publication | null>(null);
  let taskOpen = $state(false);
  let tasking = $state<Publication | null>(null);

  $effect(() => {
    sessionStorage.setItem("lawcrm.pub.from", dateFrom);
    sessionStorage.setItem("lawcrm.pub.to", dateTo);
  });

  const withOab = $derived(lawyers.filter((l) => l.oab && l.oab_uf));

  async function refreshStatus() {
    try {
      const s = await api.publications.status();
      lastSync = s.last_sync;
      ui.pubUnread = s.unread;
    } catch {
      /* só informativo */
    }
  }

  async function load() {
    if (fromErr || toErr) return;
    try {
      pubs = await api.publications.list({
        date_from: dateFrom || null, date_to: dateTo || null, lawyer_id: lawyerId, query: query.trim() || null,
      });
    } catch (e) {
      toast(errorMessage(e), "error");
    } finally {
      loading = false;
    }
  }

  api.lawyers.list().then((l) => (lawyers = l)).catch(() => {});
  refreshStatus();

  $effect(() => {
    void [dateFrom, dateTo, lawyerId, query, ui.dataVersion];
    const t = setTimeout(load, query ? 150 : 0);
    return () => clearTimeout(t);
  });

  if (inTauri) {
    // busca automática do dia terminou em segundo plano
    const un = listen<SyncResult>("publications-synced", () => {
      load();
      refreshStatus();
    });
    $effect(() => () => void un.then((f) => f()));
  }

  async function fetchRemote() {
    if (fromErr || toErr || !dateFrom || !dateTo) {
      toast("Confira o intervalo de datas.", "error");
      return;
    }
    fetching = true;
    try {
      const r = await api.publications.fetch(dateFrom, dateTo);
      const base = r.new
        ? `${r.new} publicaç${r.new > 1 ? "ões novas" : "ão nova"} no DJEN`
        : r.fetched ? "Nenhuma publicação nova no DJEN" : "Nenhuma publicação no DJEN nesse período";
      toast(r.errors.length ? `${base}. Falhou: ${r.errors.join("; ")}` : `${base}.`, r.errors.length ? "error" : "success", r.errors.length ? 12000 : 5000);
      await load();
      await refreshStatus();
    } catch (e) {
      toast(errorMessage(e), "error", 9000);
    } finally {
      fetching = false;
    }
  }

  const shown = $derived(onlyUnread ? pubs.filter((p) => !p.read_at) : pubs);
  const unreadHere = $derived(pubs.filter((p) => !p.read_at).length);

  function replace(p: Publication) {
    pubs = pubs.map((x) => (x.id === p.id ? p : x));
    if (viewing?.id === p.id) viewing = p;
    refreshStatus();
  }

  async function view(p: Publication) {
    viewing = p;
    viewOpen = true;
    if (!p.read_at) {
      try {
        replace(await api.publications.markRead(p.id, true));
      } catch {
        /* não impede a leitura */
      }
    }
  }

  function toTask(p: Publication) {
    viewOpen = false;
    tasking = p;
    taskOpen = true;
  }

  async function taskCreated() {
    if (!tasking) return;
    try {
      replace(await api.publications.get(tasking.id));
    } catch {
      load();
    }
  }

  function excerpt(t: string) {
    const flat = t.replace(/\s+/g, " ").trim();
    return flat.length > 420 ? `${flat.slice(0, 420)}…` : flat;
  }

  function onPageKey(e: KeyboardEvent) {
    const t = e.target as HTMLElement;
    if (["INPUT", "TEXTAREA", "SELECT"].includes(t.tagName) || viewOpen || taskOpen) return;
    if (e.key === "/") {
      e.preventDefault();
      searchEl?.focus();
    } else if (e.key === "F5" || ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "r")) {
      e.preventDefault();
      if (!fetching) fetchRemote();
    }
  }
</script>

<svelte:window onkeydown={onPageKey} />

<div class="page">
  <div class="page-head">
    <div>
      <h1>Andamentos</h1>
      <p class="muted">
        Publicações do DJEN (CNJ) de todos os tribunais, pela OAB dos advogados do escritório.
        {#if lastSync}Consultado até {formatDate(lastSync)}.{/if}
      </p>
    </div>
    <button class="primary" onclick={fetchRemote} disabled={fetching || !withOab.length} aria-keyshortcuts="F5"
      title="Busca no DJEN as publicações do período escolhido (precisa de internet)">
      <span class={{ spin: fetching }}><Icon name="refresh" size={16} /></span>{fetching ? "Buscando no DJEN…" : "Atualizar"}
    </button>
  </div>

  {#if !loading && !withOab.length}
    <div class="card">
      <EmptyState icon="news" title="Cadastre a OAB dos advogados"
        text="O LawCRM busca no DJEN as publicações pelo número da OAB e UF de cada advogado ativo cadastrado em Configurações."
        action="Ir para Configurações" onaction={() => router.go("configuracoes")} />
    </div>
  {:else}
    <div class="toolbar">
      <div class="range" role="group" aria-label="Período">
        <label>De <DateInput id="pub-from" bind:value={dateFrom} bind:error={fromErr} aria-label="Data inicial" /></label>
        <label>até <DateInput id="pub-to" bind:value={dateTo} bind:error={toErr} aria-label="Data final" /></label>
      </div>
      {#if withOab.length > 1}
        <select bind:value={lawyerId} aria-label="Advogado" class="sel">
          <option value={null}>Todos os advogados</option>
          {#each withOab as l (l.id)}<option value={l.id}>{l.name} — OAB/{l.oab_uf} {l.oab}</option>{/each}
        </select>
      {/if}
      <div class="search">
        <Icon name="search" size={16} />
        <input bind:this={searchEl} bind:value={query} type="search"
          placeholder="Buscar no texto, processo, cliente…" aria-label="Buscar publicações" />
        <kbd aria-hidden="true">/</kbd>
      </div>
      <label class="toggle"><input type="checkbox" bind:checked={onlyUnread} /> Só não lidas {#if unreadHere}({unreadHere}){/if}</label>
    </div>
    {#if fromErr || toErr}<p class="err">{fromErr || toErr}</p>{/if}

    {#if loading}
      <p class="muted">Carregando…</p>
    {:else if !shown.length}
      <div class="card">
        <EmptyState icon="news" title={pubs.length ? "Tudo lido" : "Nenhuma publicação no período"}
          text={pubs.length ? "Não há publicações não lidas com esses filtros." :
            "Clique em Atualizar para buscar no DJEN as publicações do período. Elas ficam salvas no computador."}
          action={pubs.length ? undefined : "Atualizar"} onaction={pubs.length ? undefined : fetchRemote} />
      </div>
    {:else}
      <p class="muted small">{shown.length} publicaç{shown.length > 1 ? "ões" : "ão"}</p>
      <ul class="list">
        {#each shown as p (p.id)}
          <li class={["occ card", { unread: !p.read_at }]}>
            <div class="date">
              <strong>{formatDate(p.date).slice(0, 5)}</strong>
              <span>{p.date.slice(0, 4)}</span>
            </div>
            <div class="main">
              <div class="line1">
                {#if !p.read_at}<span class="dot" title="Não lida" aria-label="Não lida"></span>{/if}
                <strong>{p.court ?? "Tribunal"}</strong>
                {#if p.organ}<span class="muted organ">· {p.organ}</span>{/if}
              </div>
              <div class="tags">
                {#if p.kind}<Badge label={p.kind} tone="blue" />{/if}
                {#if p.doc_type}<Badge label={p.doc_type} tone="gray" />{/if}
                {#if p.class_name}<span class="muted cls">{p.class_name}</span>{/if}
              </div>
              <div class="refs">
                {#if p.case_number}
                  {#if p.case_id}
                    <a href={`#/processos/${p.case_id}`}>{formatCaseNumber(p.case_number)}</a>
                  {:else}
                    <span>{formatCaseNumber(p.case_number)}</span><span class="muted"> (não cadastrado)</span>
                  {/if}
                {/if}
                {#if p.client_id}<span class="muted"> · </span><a href={`#/clientes/${p.client_id}`}>{p.client_name}</a>{/if}
              </div>
              <p class="excerpt">{excerpt(p.text)}</p>
              <p class="muted lawyers">{p.lawyers.length > 1 ? "Advogados intimados" : "Advogado intimado"}: {p.lawyers.join(", ")}</p>
            </div>
            <div class="actions">
              {#if p.task_id && p.task_status}
                <span class="done"><Icon name="check" size={15} />Tarefa {p.task_status.toLowerCase()}</span>
              {:else}
                <button class="primary" onclick={() => toTask(p)}>Transformar em tarefa</button>
              {/if}
              <button onclick={() => view(p)}>Ver publicação</button>
            </div>
          </li>
        {/each}
      </ul>
      {#if shown.length >= 2000}<p class="muted small">Mostrando as 2.000 mais recentes. Reduza o período para ver as demais.</p>{/if}
    {/if}
  {/if}
</div>

<PublicationView bind:open={viewOpen} pub={viewing} ontask={toTask} onchanged={replace} />
<PublicationTaskForm bind:open={taskOpen} pub={tasking} onsaved={taskCreated} />

<style>
  .toolbar { display: flex; flex-wrap: wrap; gap: 0.75rem; align-items: center; margin-bottom: 0.75rem; }
  .range { display: flex; gap: 0.5rem; align-items: center; }
  .range label { display: flex; align-items: center; gap: 0.4rem; font-weight: 400; white-space: nowrap; }
  .range :global(input) { width: 8.2rem; }
  .sel { width: auto; max-width: 17rem; }
  .search {
    flex: 1; min-width: 220px; display: flex; align-items: center; gap: 0.5rem;
    background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius); padding: 0 0.65rem;
    color: var(--text-muted);
  }
  .search:focus-within { outline: 2px solid var(--accent); }
  .search input { border: none; padding: 0.5rem 0; background: transparent; }
  .search input:focus { outline: none; }
  .toggle { display: flex; align-items: center; gap: 0.4rem; font-weight: 400; cursor: pointer; white-space: nowrap; }
  .toggle input { width: auto; }
  .small { font-size: 0.85rem; margin: 0 0 0.5rem; }
  .err { color: var(--danger); font-size: 0.85rem; }
  .list { list-style: none; margin: 0; padding: 0; display: grid; gap: 0.6rem; }
  .occ {
    display: grid; grid-template-columns: 3.6rem minmax(0, 1fr) 12.8rem; gap: 0.9rem; align-items: start;
    padding: 0.85rem 1rem; border-left: 3px solid transparent;
  }
  .occ.unread { border-left-color: var(--accent); }
  .date { display: grid; justify-items: center; background: var(--surface-2); border-radius: var(--radius); padding: 0.35rem 0.2rem; }
  .date strong { font-size: 1rem; }
  .date span { font-size: 0.75rem; color: var(--text-muted); }
  .main { display: grid; gap: 0.3rem; min-width: 0; }
  .line1 { display: flex; align-items: baseline; gap: 0.35rem; min-width: 0; }
  .organ { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .dot { width: 8px; height: 8px; border-radius: 50%; background: var(--accent); flex: none; align-self: center; }
  .tags { display: flex; flex-wrap: wrap; gap: 0.35rem; align-items: center; }
  .cls { font-size: 0.82rem; }
  .refs { font-size: 0.9rem; }
  .excerpt { margin: 0.1rem 0 0; font-size: 0.9rem; line-height: 1.45; display: -webkit-box; -webkit-line-clamp: 3; line-clamp: 3; -webkit-box-orient: vertical; overflow: hidden; }
  .lawyers { margin: 0; font-size: 0.8rem; }
  .actions { display: grid; gap: 0.4rem; justify-items: stretch; }
  .actions button { justify-content: center; white-space: nowrap; }
  .done { display: flex; align-items: center; justify-content: center; gap: 0.3rem; color: var(--success, #146c2e); font-size: 0.88rem; font-weight: 600; padding: 0.4rem 0; }
  .spin { display: inline-flex; animation: spin 1s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
  @media (max-width: 900px) {
    .occ { grid-template-columns: 3.6rem minmax(0, 1fr); }
    .actions { grid-column: 2; grid-template-columns: 1fr 1fr; min-width: 0; }
  }
</style>
