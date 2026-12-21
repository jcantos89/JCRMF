<script lang="ts">
  import { api, errorMessage, type CaseDetail } from "../lib/api";
  import Badge from "../lib/components/Badge.svelte";
  import CaseForm from "../lib/components/CaseForm.svelte";
  import EventTimeline from "../lib/components/EventTimeline.svelte";
  import { confirmDestructive } from "../lib/confirm.svelte";
  import { maskCNJ } from "../lib/documents";
  import { formatBRL, formatDate, todayISO } from "../lib/format";
  import { CASE_STATUSES } from "../lib/legal";
  import { router } from "../lib/router.svelte";
  import { toast } from "../lib/toast.svelte";
  import { ui } from "../lib/ui.svelte";

  let { id }: { id: number } = $props();

  let data = $state<CaseDetail | null>(null);
  let k = $derived(data?.case);
  let notFound = $state(false);
  let editOpen = $state(false);
  let newOpen = $state(false);
  let composer = $state<HTMLTextAreaElement>();

  async function load() {
    try {
      data = await api.cases.detail(id);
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
    const label = k.number ? maskCNJ(k.number) : "sem número";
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
  const isLate = (t: { status: string; due_date: string | null }) =>
    t.status !== "Concluída" && !!t.due_date && t.due_date < today;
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
        <h1 class={{ mono: !!k.number }}>{k.number ? maskCNJ(k.number) : "Processo sem número"}</h1>
        <p class="meta muted">
          <a href={`#/clientes/${k.client_id}`}>{k.client_name}</a>
          {#if k.opposing_party}<span>× {k.opposing_party}</span>{/if}
          <Badge label={k.area} tone="slate" />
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
            <dt>Tribunal</dt><dd>{k.court ?? "—"}</dd>
            <dt>Responsável</dt><dd>{k.lawyer_name ?? "—"}</dd>
            <dt>Valor da causa</dt><dd class="num">{k.value_claim ? formatBRL(k.value_claim) : "—"}</dd>
            <dt>Distribuído</dt><dd>{formatDate(k.opened_at) || "—"}</dd>
            {#if k.closed_at}<dt>Encerrado</dt><dd>{formatDate(k.closed_at)}</dd>{/if}
          </dl>
          {#if k.notes}<p class="notes">{k.notes}</p>{/if}
        </section>

        <section class="card">
          <h2 class="sec">Financeiro do processo</h2>
          <div class="fin">
            <div><span class="muted">Recebido</span><strong>{formatBRL(data.finance.received)}</strong></div>
            <div><span class="muted">A receber</span><strong>{formatBRL(data.finance.to_receive)}</strong></div>
            <div><span class="muted">Despesas</span><strong>{formatBRL(data.finance.paid + data.finance.to_pay)}</strong></div>
            <div><span class="muted">Resultado realizado</span>
              <strong class={{ pos: data.finance.result > 0, neg: data.finance.result < 0 }}>{formatBRL(data.finance.result)}</strong></div>
          </div>
        </section>

        <section class="card">
          <h2 class="sec">Tarefas <span class="count">{data.tasks.filter((t) => t.status !== "Concluída").length}</span></h2>
          {#if data.tasks.length === 0}
            <p class="muted small">Nenhuma tarefa para este processo.</p>
          {:else}
            <ul class="tasks">
              {#each data.tasks as t (t.id)}
                <li class={{ done: t.status === "Concluída" }}>
                  <span class="grow">{t.title}</span>
                  <span class={["due", { late: isLate(t), today: t.due_date === today && t.status !== "Concluída" }]}>
                    {t.due_date === today ? "Hoje" : isLate(t) ? `Atrasada · ${formatDate(t.due_date)}` : formatDate(t.due_date)}
                  </span>
                </li>
              {/each}
            </ul>
          {/if}
        </section>
      </aside>
    </div>
  {/if}
</div>

<CaseForm bind:open={editOpen} kase={k ?? null} onsaved={() => load()} />
<CaseForm bind:open={newOpen} onsaved={(c) => router.go("processos", c.id)} />

<style>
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
  .tasks { list-style: none; margin: 0; padding: 0; display: grid; gap: 0.5rem; font-size: 0.93rem; }
  .tasks li { display: flex; gap: 0.5rem; align-items: baseline; }
  .tasks li.done { opacity: 0.55; text-decoration: line-through; }
  .grow { flex: 1; }
  .due { font-size: 0.82rem; color: var(--text-muted); white-space: nowrap; }
  .due.late { color: var(--danger); font-weight: 600; }
  .due.today { color: var(--warning); font-weight: 600; }
  .small { font-size: 0.9rem; margin: 0; }
  @media (max-width: 1050px) { .cols { grid-template-columns: 1fr; } }
</style>
