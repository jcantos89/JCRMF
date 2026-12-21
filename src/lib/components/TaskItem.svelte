<script lang="ts">
  // Linha de tarefa: marcar como concluída (clique ou Espaço), abrir para editar (Enter).
  import { api, errorMessage, type Task } from "../api";
  import { formatCaseNumber } from "../documents";
  import { bucketOf, dueLabel, reminderShort } from "../tasks";
  import { toast } from "../toast.svelte";
  import { ui } from "../ui.svelte";
  import Badge from "./Badge.svelte";
  import Icon from "./Icon.svelte";

  let {
    task,
    today,
    onedit,
    showLinks = true,
  }: { task: Task; today: string; onedit: (t: Task) => void; showLinks?: boolean } = $props();

  const done = $derived(task.status === "Concluída");
  const bucket = $derived(bucketOf(task, today));
  let busy = $state(false);

  async function toggle() {
    if (busy) return;
    busy = true;
    const next = done ? "Pendente" : "Concluída";
    try {
      await api.tasks.setStatus(task.id, next);
      toast(next === "Concluída" ? `Concluída: ${task.title}` : "Tarefa reaberta.", "success", 2500);
      ui.dataChanged();
    } catch (e) {
      toast(errorMessage(e), "error");
    } finally {
      busy = false;
    }
  }

  // Espaço conclui/reabre (Enter mantém o comportamento padrão do botão: abrir).
  function onkeydown(e: KeyboardEvent) {
    if (e.key === " ") {
      e.preventDefault();
      toggle();
    }
  }
</script>

<li class={["task", { done }]}>
  <button class={["check", { on: done }]} role="checkbox" aria-checked={done} tabindex="-1"
    aria-label={done ? "Reabrir tarefa" : "Marcar como concluída"} onclick={toggle} disabled={busy}>
    {#if done}<svg viewBox="0 0 24 24" width="14" height="14" aria-hidden="true"><path d="M5 12l5 5L20 7" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" /></svg>{/if}
  </button>
  <button class="body" onclick={() => onedit(task)} {onkeydown}
    aria-label={`${task.title}, ${dueLabel(task.due_date, task.status, today)}${task.due_time ? ` às ${task.due_time}` : ""}${done ? ", concluída" : ""}. Espaço conclui, Enter abre.`}>
    <span class="title">{task.title}</span>
    {#if showLinks && (task.case_id || task.client_name || task.assignee_name)}
      <span class="meta muted">
        {#if task.case_id}<span class="mono">{task.case_number ? formatCaseNumber(task.case_number) : "Processo"}</span>{/if}
        {#if task.client_name}<span>{task.client_name}</span>{/if}
        {#if task.assignee_name}<span>· {task.assignee_name}</span>{/if}
      </span>
    {/if}
  </button>
  <span class="right">
    {#if task.status === "Em andamento"}<Badge label="Em andamento" />{/if}
    {#if task.priority === "Alta" || task.priority === "Urgente"}<Badge label={task.priority} />{/if}
    {#if task.reminder_minutes && !done}
      <span class={["bell", { sent: !!task.reminder_sent_at }]}
        title={task.reminder_sent_at ? "Lembrete já mostrado" : `Lembrete ${reminderShort(task.reminder_minutes)} antes`}>
        <Icon name="bell" size={13} /><span class="sr">Lembrete {reminderShort(task.reminder_minutes)} antes</span>
      </span>
    {/if}
    <span class={["due", bucket]}>{dueLabel(task.due_date, task.status, today)}{task.due_time ? ` · ${task.due_time}` : ""}</span>
  </span>
</li>

<style>
  .task { display: flex; flex-wrap: wrap; align-items: center; gap: 0.35rem 0.7rem; padding: 0.55rem 0.9rem; border-bottom: 1px solid var(--border); }
  .task:last-child { border-bottom: none; }
  .task:hover { background: var(--surface-2); }
  .task:focus-within { background: var(--surface-2); }
  .body:focus-visible { outline: none; }
  .task:has(.body:focus-visible) { box-shadow: inset 3px 0 0 var(--accent); }
  .check {
    flex: none; width: 20px; height: 20px; padding: 0; border-radius: 50%; border: 2px solid var(--text-muted);
    display: grid; place-items: center; background: transparent; color: #fff;
  }
  .check:hover { border-color: var(--success); }
  .check.on { background: var(--success); border-color: var(--success); }
  .right { display: flex; align-items: center; gap: 0.5rem; margin-left: auto; }
  .body { flex: 1 1 12rem; min-width: 0; display: grid; gap: 0.05rem; text-align: left; border: none; background: transparent; padding: 0; justify-items: start; }
  .body:hover { background: transparent; }
  .title { font-weight: 500; }
  .done .title { text-decoration: line-through; color: var(--text-muted); }
  .meta { font-size: 0.83rem; display: flex; gap: 0.4rem; flex-wrap: wrap; }
  .mono { font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; font-size: 0.8rem; }
  .due { font-size: 0.85rem; white-space: nowrap; color: var(--text-muted); text-align: right; }
  .due.atrasadas { color: var(--danger); font-weight: 600; }
  .due.hoje { color: var(--warning); font-weight: 600; }
  .bell { display: inline-flex; color: var(--accent); }
  .bell.sent { color: var(--text-muted); }
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); white-space: nowrap; }
</style>
