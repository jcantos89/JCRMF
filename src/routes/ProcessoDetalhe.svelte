<script lang="ts">
  import { untrack } from "svelte";
  import { api, errorMessage, type CaseDetail, type Task } from "../lib/api";
  import TaskForm from "../lib/components/TaskForm.svelte";
  import TaskItem from "../lib/components/TaskItem.svelte";
  import TransactionForm from "../lib/components/TransactionForm.svelte";
  import Badge from "../lib/components/Badge.svelte";
  import CaseForm from "../lib/components/CaseForm.svelte";
  import EventTimeline from "../lib/components/EventTimeline.svelte";
  import { confirmDestructive } from "../lib/confirm.svelte";
  import { formatCaseNumber } from "../lib/documents";
  import { formatBRL, formatDate, todayISO } from "../lib/format";
  import { areaLabel, CASE_STATUSES } from "../lib/legal";
  import { router } from "../lib/router.svelte";
  import { toast } from "../lib/toast.svelte";
  import { ui } from "../lib/ui.svelte";

  let { id }: { id: number } = $props();

  let data = $state<CaseDetail | null>(null);
  let taskList = $state<Task[]>([]);
  let taskEditOpen = $state(false);
  let taskEditing = $state<Task | null>(null);
  let k = $derived(data?.case);
  let notFound = $state(false);
  let editOpen = $state(false);
  let newOpen = $state(false);
  let txOpen = $state(false);
  let composer = $state<HTMLTextAreaElement>();

  async function load() {
    try {
      [data, taskList] = await Promise.all([
        api.cases.detail(id),
        api.tasks.list({ case_id: id, include_done: true }),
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

  let seenVersion = ui.dataVersion;
  $effect(() => {
    const v = ui.dataVersion;
    if (v !== seenVersion) {
      seenVersion = v;
      untrack(load);
    }
  });

  // Tarefa rápida (Ctrl+Shift+T) nesta ficha já vem vinculada ao processo.
  $effect(() => {
    const kk = k;
    if (!kk) return;
    ui.taskContext = {
      case_id: kk.id,
      case_label: kk.number ? formatCaseNumber(kk.number) : "Processo sem número",
      client_id: kk.client_id,
      client_name: kk.client_name,
    };
    return () => (ui.taskContext = null);
  });

  $effect(() => {
    const r = ui.newRequest;
    if (r && r.section === "processos") {
      ui.newRequest = null;
      newOpen = true;
    }
  });

  function onWindowKey(e: KeyboardEvent) {
    if (!(e.ctrlKey || e.metaKey) || e.shiftKey || !data || newOpen || editOpen) return;
    if (e.key.toLowerCase() === "e") {
      e.preventDefault();
      editOpen = true;
    }
  }

  async function changeStatus(e: Event & { currentTarget: HTMLSelectElement }) {
    const status = e.currentTarget.value;
    try {
      await api.cases.setStatus(id, status);
      toast(`Status alterado para “${status}”.`);
      await load();
    } catch (err) {
      toast(errorMessage(err), "error");
      await load();
    }
  }

  async function remove() {
    if (!k) return;
    const label = k.number ? formatCaseNumber(k.number) : "sem número";
    const ok = await confirmDestructive(
      "Excluir processo?",
      `O processo ${label} e todos os seus andamentos serão excluídos permanentemente.`,
    );
    if (!ok) return;
    try {
      await api.cases.remove(id);
      toast("Processo excluído.");
      router.go("processos");
    } catch (err) {
      toast(errorMessage(err), "error");
    }
  }

  const today = todayISO();

  async function copyLawyer() {
    if (!data?.case.lawyer_id) return;
    try {
      const q = await api.lawyers.copyQualification(data.case.lawyer_id);
      toast(
        q.missing.length
          ? `Qualificação copiada, mas faltam no cadastro do advogado: ${q.missing.join(", ")}.`
          : "Qualificação do advogado copiada.",
        q.missing.length ? "info" : "success",
      );
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }
</script>

<svelte:window onkeydown={onWindowKey} />

<div class="page">
  <a class="back" href="#/processos"><span aria-hidden="true">←</span> Processos</a>

  {#if notFound}
    <div class="card"><p>Processo não encontrado. Ele pode ter sido excluído.</p></div>
  {:else if !data || !k}
    <p class="muted">Carregando…</p>
  {:else}
    <div class="page-head">
      <div class="title">
        <h1 class={{ mono: !!k.number && k.kind === "Judicial" }}>
          {k.number ? formatCaseNumber(k.number) : k.kind === "Judicial" ? "Processo sem número" : "Procedimento extrajudicial"}
        </h1>
        <p class="meta muted">
          <a href={`#/clientes/${k.client_id}`}>{k.client_name}</a>
          {#if k.opposing_party}<span>× {k.opposing_party}</span>{/if}
          <Badge label={areaLabel(k.area)} tone="slate" />
          {#if k.kind === "Extrajudicial"}<Badge label="Extrajudicial" tone="amber" />{/if}
        </p>
      </div>
      <div class="actions">
        <button class="ghost danger-text" onclick={remove}>Excluir</button>
        <label class="status">
          <span class="sr-only">Status</span>
          <select value={k.status} onchange={changeStatus} class={`st-${k.status}`}>
            {#each CASE_STATUSES as s (s)}<option value={s}>{s}</option>{/each}
          </select>
        </label>
        <button onclick={() => (editOpen = true)} title="Editar (Ctrl+E)" aria-keyshortcuts="Control+E">Editar</button>
      </div>
    </div>

    <div class="cols">
      <section aria-label="Andamentos">
        <h2 class="sec">Andamentos <span class="count">{data.events.length}</span></h2>
        <EventTimeline caseId={k.id} events={data.events} onchange={load} bind:composer />
      </section>

      <aside class="side">
        <section class="card">
          <h2 class="sec">Detalhes</h2>
          <dl>
            <dt>{k.kind === "Judicial" ? "Tribunal" : "Órgão"}</dt><dd>{k.court ?? "—"}</dd>
            <dt>Responsável</dt>
            <dd>
              {k.lawyer_name ?? "—"}
              {#if k.lawyer_id}
                <button class="ghost link" onclick={copyLawyer} title="Copia a qualificação do advogado responsável">
                  Copiar qualificação
                </button>
              {/if}
            </dd>
            <dt>Valor da causa</dt><dd class="num">{k.value_claim ? formatBRL(k.value_claim) : "—"}</dd>
            <dt>{k.kind === "Judicial" ? "Distribuído" : "Iniciado"}</dt><dd>{formatDate(k.opened_at) || "—"}</dd>
            {#if k.closed_at}<dt>Encerrado</dt><dd>{formatDate(k.closed_at)}</dd>{/if}
          </dl>
          {#if k.notes}<p class="notes">{k.notes}</p>{/if}
        </section>

        <section class="card">
          <h2 class="sec">Financeiro do processo
            <button class="ghost add" onclick={() => (txOpen = true)}>+ Lançamento</button></h2>
          <div class="fin">
            <div><span class="muted">Recebido</span><strong>{formatBRL(data.finance.received)}</strong></div>
            <div><span class="muted">A receber</span><strong>{formatBRL(data.finance.to_receive)}</strong></div>
            <div><span class="muted">Despesas</span><strong>{formatBRL(data.finance.paid + data.finance.to_pay)}</strong></div>
            <div><span class="muted">Resultado realizado</span>
              <strong class={{ pos: data.finance.result > 0, neg: data.finance.result < 0 }}>{formatBRL(data.finance.result)}</strong></div>
          </div>
        </section>

        <section class="card">
          <h2 class="sec">
            Tarefas <span class="count">{taskList.filter((t) => t.status !== "Concluída").length}</span>
            <button class="ghost add" onclick={() => (ui.quickTaskOpen = true)} title="Nova tarefa (Ctrl+Shift+T)">+ Nova</button>
          </h2>
          {#if taskList.length === 0}
            <p class="muted small">Nenhuma tarefa para este processo.</p>
          {:else}
            <ul class="tasks">
              {#each taskList as t (t.id)}
                <TaskItem task={t} {today} showLinks={false} onedit={(x) => { taskEditing = x; taskEditOpen = true; }} />
              {/each}
            </ul>
          {/if}
        </section>
      </aside>
    </div>
  {/if}
</div>

<TaskForm bind:open={taskEditOpen} task={taskEditing} />
<TransactionForm bind:open={txOpen} preset={k ? {
  case_id: k.id, case_label: k.number ? formatCaseNumber(k.number) : "Processo sem número", client_id: k.client_id, client_name: k.client_name,
} : null} />
<CaseForm bind:open={editOpen} kase={k ?? null} onsaved={() => load()} />
<CaseForm bind:open={newOpen} onsaved={(c) => router.go("processos", c.id)} />

<style>
  .link { font-size: 0.8rem; padding: 0 0.3rem; color: var(--accent); min-height: 0; }
  .back { display: inline-block; margin-bottom: 0.75rem; text-decoration: none; color: var(--text-muted); font-size: 0.92rem; }
  .back:hover { color: var(--accent); }
  .title { min-width: 0; }
  h1.mono { font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; font-size: 1.35rem; letter-spacing: 0.01em; }
  .meta { display: flex; flex-wrap: wrap; gap: 0.6rem; align-items: center; }
  .meta a { color: var(--text); font-weight: 600; }
  .actions { display: flex; gap: 0.5rem; align-items: center; }
  .danger-text { color: var(--danger); }
  .status select { width: auto; font-weight: 600; }
  .st-Ativo { color: var(--success); }
  .st-Suspenso { color: var(--warning); }
  .cols { display: grid; grid-template-columns: minmax(0, 1.7fr) minmax(280px, 1fr); gap: 1.25rem; align-items: start; }
  .side { display: grid; gap: 1rem; }
  .sec { font-size: 0.8rem; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-muted); margin-bottom: 0.7rem; display: flex; gap: 0.4rem; align-items: center; }
  .count { background: var(--surface-2); border-radius: 999px; padding: 0 0.45rem; font-size: 0.78rem; }
  dl { display: grid; grid-template-columns: max-content 1fr; gap: 0.4rem 1rem; margin: 0; font-size: 0.93rem; }
  dt { color: var(--text-muted); }
  dd { margin: 0; }
  .num { font-variant-numeric: tabular-nums; }
  .notes { white-space: pre-wrap; margin: 0.8rem 0 0; padding-top: 0.7rem; border-top: 1px solid var(--border); font-size: 0.93rem; }
  .fin { display: grid; grid-template-columns: 1fr 1fr; gap: 0.7rem 1rem; }
  .fin div { display: grid; }
  .fin span { font-size: 0.82rem; }
  .fin strong { font-variant-numeric: tabular-nums; }
  .pos { color: var(--success); }
  .neg { color: var(--danger); }
  .tasks { list-style: none; margin: 0 -1.1rem -1rem; padding: 0; font-size: 0.93rem; border-top: 1px solid var(--border); }
  .add { margin-left: auto; text-transform: none; letter-spacing: 0; padding: 0.1rem 0.5rem; font-size: 0.85rem; color: var(--accent); }
  .grow { flex: 1; }
  .due { font-size: 0.82rem; color: var(--text-muted); white-space: nowrap; }
  .due.late { color: var(--danger); font-weight: 600; }
  .due.today { color: var(--warning); font-weight: 600; }
  .small { font-size: 0.9rem; margin: 0; }
  @media (max-width: 1050px) { .cols { grid-template-columns: 1fr; } }
</style>
