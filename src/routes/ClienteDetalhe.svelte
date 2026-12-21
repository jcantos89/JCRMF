<script lang="ts">
  import { untrack } from "svelte";
  import { api, errorMessage, type ClientDetail, type Task, type Transaction } from "../lib/api";
  import TaskForm from "../lib/components/TaskForm.svelte";
  import TaskItem from "../lib/components/TaskItem.svelte";
  import TransactionForm from "../lib/components/TransactionForm.svelte";
  import Badge from "../lib/components/Badge.svelte";
  import CaseForm from "../lib/components/CaseForm.svelte";
  import ClientForm from "../lib/components/ClientForm.svelte";
  import Icon from "../lib/components/Icon.svelte";
  import { confirmDestructive } from "../lib/confirm.svelte";
  import { formatDoc, maskCEP, formatCaseNumber, maskPhone } from "../lib/documents";
  import { formatBRL, formatDate, todayISO } from "../lib/format";
  import { maritalLabel, nationalityLabel } from "../lib/legal";
  import { router } from "../lib/router.svelte";
  import { toast } from "../lib/toast.svelte";
  import { ui } from "../lib/ui.svelte";

  let { id }: { id: number } = $props();

  let data = $state<ClientDetail | null>(null);
  let taskList = $state<Task[]>([]);
  let taskEditOpen = $state(false);
  let taskEditing = $state<Task | null>(null);
  let c = $derived(data?.client);
  let notFound = $state(false);
  let editOpen = $state(false);
  type Tab = "processos" | "tarefas" | "financeiro";
  let tab = $state<Tab>("processos");
  let txOpen = $state(false);
  let txEditing = $state<Transaction | null>(null);

  async function openTx(txId: number | null) {
    try {
      txEditing = txId ? await api.finance.get(txId) : null;
      txOpen = true;
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }

  async function load() {
    try {
      [data, taskList] = await Promise.all([
        api.clients.detail(id),
        api.tasks.list({ client_id: id, include_done: true }),
      ]);
      notFound = false;
    } catch (e) {
      if ((e as { code?: string })?.code === "not_found") notFound = true;
      else toast(errorMessage(e), "error");
    }
  }

  $effect(() => {
    void id;
    data = null;
    load();
  });

  // Recarrega quando algo muda fora daqui (ex.: tarefa rápida, conclusão de tarefa).
  let seenVersion = ui.dataVersion;
  $effect(() => {
    const v = ui.dataVersion;
    if (v !== seenVersion) {
      seenVersion = v;
      untrack(load);
    }
  });

  // Tarefa rápida (Ctrl+Shift+T) nesta ficha já vem vinculada ao cliente.
  $effect(() => {
    const cl = c;
    if (!cl) return;
    ui.taskContext = { client_id: cl.id, client_name: cl.name };
    return () => (ui.taskContext = null);
  });

  // Ctrl+N → novo cliente (consistente em todo o app); Ctrl+E → editar este.
  let newOpen = $state(false);
  let caseOpen = $state(false);
  $effect(() => {
    const r = ui.newRequest;
    if (r && r.section === "clientes") {
      ui.newRequest = null; // consome o pedido
      newOpen = true;
    }
  });

  function onWindowKey(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && !e.shiftKey && e.key.toLowerCase() === "e" && data && !newOpen) {
      e.preventDefault();
      editOpen = true;
    }
  }

  async function toggleArchive() {
    if (!data) return;
    try {
      const c = await api.clients.setArchived(id, !data.client.archived);
      toast(c.archived ? "Cliente arquivado." : "Cliente reativado.");
      await load();
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }

  async function copyQualification() {
    try {
      const q = await api.clients.copyQualification(id);
      if (q.missing.length) {
        toast(`Qualificação copiada, mas faltam no cadastro: ${q.missing.join(", ")}.`, "info", 7000);
      } else {
        toast("Qualificação copiada. É só colar na peça (Ctrl+V).");
      }
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }

  async function remove() {
    if (!data) return;
    const ok = await confirmDestructive(
      "Excluir cliente?",
      `“${data.client.name}” será excluído permanentemente. Esta ação não pode ser desfeita.`,
    );
    if (!ok) return;
    try {
      await api.clients.remove(id);
      toast("Cliente excluído.");
      router.go("clientes");
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }

  const tabs: { id: Tab; label: string }[] = [
    { id: "processos", label: "Processos" },
    { id: "tarefas", label: "Tarefas" },
    { id: "financeiro", label: "Financeiro" },
  ];
  const counts = $derived({
    processos: data?.cases.length ?? 0,
    tarefas: taskList.filter((t) => t.status !== "Concluída").length,
    financeiro: data?.transactions.length ?? 0,
  });

  function tabKey(e: KeyboardEvent) {
    const i = tabs.findIndex((t) => t.id === tab);
    let n = i;
    if (e.key === "ArrowRight") n = (i + 1) % tabs.length;
    else if (e.key === "ArrowLeft") n = (i - 1 + tabs.length) % tabs.length;
    else return;
    e.preventDefault();
    tab = tabs[n].id;
    document.getElementById(`tab-${tab}`)?.focus();
  }

  const today = todayISO();
  const dueClass = (due: string | null, status: string) =>
    status === "Concluída" || !due ? "" : due < today ? "overdue" : due === today ? "today" : "";
</script>

<svelte:window onkeydown={onWindowKey} />

<div class="page">
  <a class="back" href="#/clientes"><span aria-hidden="true">←</span> Clientes</a>

  {#if notFound}
    <div class="card"><p>Cliente não encontrado. Ele pode ter sido excluído.</p></div>
  {:else if !data || !c}
    <p class="muted">Carregando…</p>
  {:else}
    <div class="page-head">
      <div>
        <h1>{c.name}</h1>
        <p class="meta muted">
          <Badge label={c.kind === "PF" ? "Pessoa Física" : "Pessoa Jurídica"} tone="slate" />
          {#if c.cpf_cnpj}<span>{c.kind === "PF" ? "CPF" : "CNPJ"} {formatDoc(c.cpf_cnpj)}</span>{/if}
          {#if c.archived}<Badge label="Arquivado" />{/if}
          <span>Cliente desde {formatDate(c.created_at)}</span>
        </p>
      </div>
      <div class="actions">
        <button class="ghost danger-text" onclick={remove}>Excluir</button>
        <button onclick={toggleArchive}>{c.archived ? "Reativar" : "Arquivar"}</button>
        <button onclick={copyQualification} title="Copia a qualificação completa para colar em petições">
          <Icon name="copy" size={15} /> Copiar qualificação
        </button>
        <button class="primary" onclick={() => (editOpen = true)} aria-keyshortcuts="Control+E" title="Editar (Ctrl+E)">Editar</button>
      </div>
    </div>

    <div class="top">
      <section class="card info" aria-label="Dados de contato">
        <dl>
          <dt>E-mail</dt><dd>{#if c.email}<a href={`mailto:${c.email}`}>{c.email}</a>{:else}—{/if}</dd>
          <dt>Telefone</dt><dd>{maskPhone(c.phone ?? "") || "—"}</dd>
          <dt>Endereço</dt>
          <dd>
            {#if c.address || c.city}
              {c.address ?? ""}{c.address && c.city ? " — " : ""}{c.city ?? ""}{c.state ? `/${c.state}` : ""}
              {#if c.cep}<span class="muted"> · CEP {maskCEP(c.cep)}</span>{/if}
            {:else}—{/if}
          </dd>
          {#if c.kind === "PF"}
            <dt>Qualificação</dt>
            <dd>
              {[
                c.nationality ? nationalityLabel(c.nationality, c.sex) : null,
                maritalLabel(c.marital_status, c.sex) || null,
                c.profession,
              ].filter(Boolean).join(", ") || "—"}
              {#if c.rg}<span class="muted"> · RG {c.rg}{c.rg_issuer ? ` ${c.rg_issuer}` : ""}</span>{/if}
            </dd>
          {/if}
          {#if c.notes}<dt>Observações internas</dt><dd class="notes">{c.notes}</dd>{/if}
        </dl>
      </section>

      <section class="card fin" aria-label="Resumo financeiro do cliente">
        <div><span class="muted">Recebido</span><strong class={{ pos: data.finance.received > 0 }}>{formatBRL(data.finance.received)}</strong></div>
        <div><span class="muted">A receber</span><strong>{formatBRL(data.finance.to_receive)}</strong></div>
        <div><span class="muted">Despesas</span><strong>{formatBRL(data.finance.paid + data.finance.to_pay)}</strong></div>
        <div><span class="muted" title="Recebido − despesas pagas">Resultado realizado</span>
          <strong class={{ pos: data.finance.result > 0, neg: data.finance.result < 0 }}>{formatBRL(data.finance.result)}</strong></div>
      </section>
    </div>

    <div class="tabs" role="tablist" aria-label="Vínculos do cliente" tabindex="-1" onkeydown={tabKey}>
      {#each tabs as t (t.id)}
        <button role="tab" id={`tab-${t.id}`} aria-selected={tab === t.id} aria-controls="tabpanel"
          tabindex={tab === t.id ? 0 : -1} class={{ on: tab === t.id }} onclick={() => (tab = t.id)}>
          {t.label} <span class="count">{counts[t.id]}</span>
        </button>
      {/each}
    </div>

    <div class="card list" role="tabpanel" id="tabpanel" aria-labelledby={`tab-${tab}`}>
      {#if tab === "processos"}
        <div class="tabbar">
          <button class="ghost" onclick={() => (caseOpen = true)}>+ Novo processo para este cliente</button>
        </div>
        {#if data.cases.length === 0}
          <p class="muted empty">Nenhum processo para este cliente.</p>
        {:else}
          <ul>
            {#each data.cases as k (k.id)}
              <li>
                <a class="grow case-link" href={`#/processos/${k.id}`}>
                  <div class="mono">{k.number ? formatCaseNumber(k.number) : "Sem número"}</div>
                  <div class="sub muted">{k.area} · {k.court ?? "—"}{k.opposing_party ? ` · × ${k.opposing_party}` : ""}</div>
                </a>
                <Badge label={k.status} />
              </li>
            {/each}
          </ul>
        {/if}
      {:else if tab === "tarefas"}
        <div class="tabbar">
          <button class="ghost" onclick={() => (ui.quickTaskOpen = true)}>+ Nova tarefa para este cliente</button>
        </div>
        {#if taskList.length === 0}
          <p class="muted empty">Nenhuma tarefa vinculada.</p>
        {:else}
          <ul>
            {#each taskList as t (t.id)}
              <TaskItem task={t} {today} onedit={(x) => { taskEditing = x; taskEditOpen = true; }} />
            {/each}
          </ul>
        {/if}
      {:else}
        <div class="tabbar">
          <button class="ghost" onclick={() => openTx(null)}>+ Novo lançamento para este cliente</button>
        </div>
        {#if data.transactions.length === 0}
          <p class="muted empty">Nenhum lançamento financeiro vinculado.</p>
        {:else}
          <ul>
            {#each data.transactions as x (x.id)}
              <li>
                <div class="date muted">{formatDate(x.date)}</div>
                <button class="grow txlink" onclick={() => openTx(x.id)}>
                  <div>{x.description ?? x.category}</div>
                  <div class="sub muted">{x.category}</div>
                </button>
                <Badge label={x.status} />
                <strong class={["amount", x.direction === "in" ? "pos" : "neg"]}>
                  {x.direction === "in" ? "+" : "−"} {formatBRL(x.amount_cents)}
                </strong>
              </li>
            {/each}
          </ul>
        {/if}
      {/if}
    </div>
  {/if}
</div>

<ClientForm bind:open={editOpen} client={data?.client ?? null} onsaved={() => load()} />
<TaskForm bind:open={taskEditOpen} task={taskEditing} />
<TransactionForm bind:open={txOpen} tx={txEditing} preset={c ? { client_id: c.id, client_name: c.name } : null} />
<CaseForm bind:open={caseOpen} presetClient={c ? { id: c.id, name: c.name } : null}
  onsaved={(k) => router.go("processos", k.id)} />
<ClientForm bind:open={newOpen} onsaved={(nc) => router.go("clientes", nc.id)} />

<style>
  .back { display: inline-block; margin-bottom: 0.75rem; text-decoration: none; color: var(--text-muted); font-size: 0.92rem; }
  .back:hover { color: var(--accent); }
  .meta { display: flex; flex-wrap: wrap; gap: 0.6rem; align-items: center; }
  .actions { display: flex; gap: 0.5rem; }
  .danger-text { color: var(--danger); }
  .top { display: grid; grid-template-columns: 1.4fr 1fr; gap: 1rem; margin-bottom: 1.25rem; }
  dl { display: grid; grid-template-columns: max-content 1fr; gap: 0.45rem 1.25rem; margin: 0; }
  dt { color: var(--text-muted); font-size: 0.9rem; }
  dd { margin: 0; }
  .notes { white-space: pre-wrap; }
  .fin { display: grid; grid-template-columns: 1fr 1fr; gap: 0.9rem 1rem; align-content: center; }
  .fin div { display: grid; gap: 0.1rem; }
  .fin span { font-size: 0.85rem; }
  .fin strong { font-size: 1.15rem; font-variant-numeric: tabular-nums; }
  .pos { color: var(--success); }
  .neg { color: var(--danger); }
  .tabs { display: flex; gap: 0.25rem; border-bottom: 1px solid var(--border); margin-bottom: 0.75rem; }
  .tabs button { border: none; border-radius: 0; background: transparent; padding: 0.55rem 0.9rem; border-bottom: 2px solid transparent; margin-bottom: -1px; color: var(--text-muted); font-weight: 500; }
  .tabs button.on { color: var(--accent); border-bottom-color: var(--accent); }
  .count { background: var(--surface-2); border-radius: 999px; padding: 0 0.45rem; font-size: 0.78rem; color: var(--text-muted); }
  .list { padding: 0; }
  ul { list-style: none; margin: 0; padding: 0; }
  li { display: flex; align-items: center; gap: 0.75rem; padding: 0.7rem 1rem; border-bottom: 1px solid var(--border); }
  li:last-child { border-bottom: none; }
  .grow { flex: 1; min-width: 0; }
  .sub { font-size: 0.85rem; }
  .mono { font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; font-size: 0.92rem; }
  .date { width: 6rem; font-variant-numeric: tabular-nums; font-size: 0.9rem; }
  .amount { min-width: 9rem; text-align: right; font-variant-numeric: tabular-nums; }
  .empty { padding: 1.25rem; margin: 0; }
  .tabbar { display: flex; justify-content: flex-end; padding: 0.4rem 0.6rem; border-bottom: 1px solid var(--border); }
  .case-link { color: inherit; text-decoration: none; }
  .case-link:hover .mono { color: var(--accent); }
  @media (max-width: 1050px) { .top { grid-template-columns: 1fr; } }
  .txlink { border: none; background: none; padding: 0; text-align: left; font: inherit; color: inherit; cursor: pointer; display: block; }
  .txlink:hover { background: none; color: var(--accent); }
</style>
