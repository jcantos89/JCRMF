<script lang="ts">
  // Formulário de tarefa — usado na criação rápida (Ctrl+Shift+T) e na edição.
  import { api, errorMessage, type Lawyer, type Task, type TaskInput } from "../api";
  import { confirmDestructive } from "../confirm.svelte";
  import { formatCaseNumber } from "../documents";
  import { todayISO } from "../format";
  import { formatDateTime } from "../format";
  import { maskTime, normalizeTime, PRIORITIES, REMINDERS, TASK_STATUSES } from "../tasks";
  import { toast } from "../toast.svelte";
  import { ui } from "../ui.svelte";
  import CasePicker from "./CasePicker.svelte";
  import CaseForm from "./CaseForm.svelte";
  import ClientForm from "./ClientForm.svelte";
  import ClientPicker from "./ClientPicker.svelte";
  import DateInput from "./DateInput.svelte";
  import SlideOver from "./SlideOver.svelte";

  export interface TaskPreset {
    case_id?: number | null;
    case_label?: string;
    client_id?: number | null;
    client_name?: string;
  }

  let {
    open = $bindable(false),
    task = null,
    preset = null,
    onsaved,
  }: { open: boolean; task?: Task | null; preset?: TaskPreset | null; onsaved?: (t: Task) => void } = $props();

  let title = $state("");
  let description = $state("");
  let due = $state("");
  let dueErr = $state("");
  let time = $state("");
  let reminder = $state<number | null>(null);
  let priority = $state("Média");
  let status = $state("Pendente");
  let caseId = $state<number | null>(null);
  let caseLabel = $state("");
  let clientId = $state<number | null>(null);
  let clientName = $state("");
  let assignedTo = $state<number | null>(null);
  let lawyers = $state<Lawyer[]>([]);
  let saving = $state(false);
  let submitted = $state(false);
  // Processo / cliente novos sem sair da tarefa
  let caseOpen = $state(false);
  let clientOpen = $state(false);

  $effect(() => {
    if (!open) return;
    const t = task;
    const p = preset;
    title = t?.title ?? "";
    description = t?.description ?? "";
    due = t ? (t.due_date ?? "") : todayISO();
    time = t?.due_time ?? "";
    reminder = t?.reminder_minutes ?? null;
    priority = t?.priority ?? "Média";
    status = t?.status ?? "Pendente";
    caseId = t?.case_id ?? p?.case_id ?? null;
    caseLabel = t ? (t.case_number ? formatCaseNumber(t.case_number) : t.case_id ? "Processo sem número" : "") : (p?.case_label ?? "");
    clientId = t?.client_id ?? p?.client_id ?? null;
    clientName = t?.client_name ?? p?.client_name ?? "";
    assignedTo = t?.assigned_to ?? null;
    submitted = false;
    api.lawyers.list().then((l) => (lawyers = l)).catch(() => (lawyers = []));
  });

  function shiftDays(n: number) {
    const d = new Date();
    d.setDate(d.getDate() + n);
    due = todayISO(d);
  }

  const titleErr = $derived(title.trim() ? "" : "Informe o título.");
  const timeErr = $derived.by(() => {
    if (normalizeTime(time) === null) return "Hora inválida (HH:MM).";
    if (time.trim() && !due) return "Informe a data do prazo.";
    return "";
  });
  const reminderErr = $derived(reminder !== null && !due ? "O lembrete precisa de um prazo." : "");
  // Já avisado e nada mudou no prazo: mostra quando foi.
  const reminderSent = $derived(
    task?.reminder_sent_at &&
      task.due_date === (due || null) &&
      task.due_time === (normalizeTime(time) || null) &&
      task.reminder_minutes === reminder
      ? task.reminder_sent_at
      : null,
  );

  function pickReminder(v: string) {
    reminder = v === "" ? null : Number(v);
    // Lembrete precisa de hora: sugere 09:00 se ainda não houver.
    if (reminder !== null && !time.trim()) time = "09:00";
  }

  async function submit(e?: Event) {
    e?.preventDefault();
    submitted = true;
    if (titleErr) return document.getElementById("tf-title")?.focus();
    if (dueErr) return document.getElementById("tf-due")?.focus();
    if (timeErr) return document.getElementById("tf-time")?.focus();
    if (reminderErr) return document.getElementById("tf-reminder")?.focus();
    const input: TaskInput = {
      title,
      description: description.trim() || null,
      due_date: due || null,
      due_time: normalizeTime(time) || null,
      reminder_minutes: reminder,
      priority,
      status,
      case_id: caseId,
      client_id: clientId,
      assigned_to: assignedTo,
    };
    saving = true;
    try {
      const saved = task ? await api.tasks.update(task.id, input) : await api.tasks.create(input);
      toast(task ? "Tarefa atualizada." : "Tarefa criada.");
      open = false;
      ui.dataChanged();
      onsaved?.(saved);
    } catch (err) {
      toast(errorMessage(err), "error");
    } finally {
      saving = false;
    }
  }

  async function remove() {
    if (!task) return;
    if (!(await confirmDestructive("Excluir tarefa?", `“${task.title}” será excluída.`))) return;
    try {
      await api.tasks.remove(task.id);
      toast("Tarefa excluída.");
      open = false;
      ui.dataChanged();
    } catch (err) {
      toast(errorMessage(err), "error");
    }
  }
</script>

<SlideOver bind:open title={task ? "Editar tarefa" : "Nova tarefa"} onsubmitshortcut={() => submit()}>
  <form id="task-form" onsubmit={submit} novalidate>
    <label>
      <span>O que precisa ser feito? <span class="req" aria-hidden="true">*</span></span>
      <input id="tf-title" data-autofocus bind:value={title} maxlength="200" aria-invalid={submitted && !!titleErr}
        placeholder="Ex.: Protocolar contestação" autocomplete="off" />
      {#if submitted && titleErr}<span class="err">{titleErr}</span>{/if}
    </label>

    <div class="row">
      <label>
        Prazo
        <DateInput id="tf-due" bind:value={due} bind:error={dueErr} />
        {#if dueErr}<span class="err">{dueErr}</span>{/if}
      </label>
      <div class="quick" role="group" aria-label="Atalhos de prazo">
        <button type="button" onclick={() => shiftDays(0)}>Hoje</button>
        <button type="button" onclick={() => shiftDays(1)}>Amanhã</button>
        <button type="button" onclick={() => shiftDays(7)}>+7 dias</button>
        <button type="button" onclick={() => { due = ""; time = ""; reminder = null; }}>Sem prazo</button>
      </div>
    </div>

    <div class="row time">
      <label>
        Hora
        <input id="tf-time" bind:value={time} oninput={() => (time = maskTime(time))}
          onblur={() => { const n = normalizeTime(time); if (n) time = n; }}
          inputmode="numeric" placeholder="HH:MM" maxlength="5" autocomplete="off"
          aria-invalid={!!timeErr && (submitted || time.length >= 4)} disabled={!due} />
        {#if timeErr && (submitted || time.length >= 4)}<span class="err">{timeErr}</span>{/if}
      </label>
      <label>
        Lembrete
        <select id="tf-reminder" value={reminder === null ? "" : String(reminder)}
          onchange={(e) => pickReminder(e.currentTarget.value)} disabled={!due} aria-invalid={!!reminderErr}>
          <option value="">Sem lembrete</option>
          {#each REMINDERS as [m, label] (m)}<option value={String(m)}>{label}</option>{/each}
        </select>
        {#if reminderErr}<span class="err">{reminderErr}</span>
        {:else if reminderSent}<span class="hint">Lembrete mostrado em {formatDateTime(reminderSent)}. Mude a data ou a hora para avisar de novo.</span>
        {:else if reminder !== null}<span class="hint">Notificação do sistema, com o LawCRM aberto ou na bandeja.</span>{/if}
      </label>
    </div>

    <fieldset>
      <legend>Prioridade</legend>
      <div class="seg" role="radiogroup" aria-label="Prioridade">
        {#each PRIORITIES as p (p)}
          <button type="button" role="radio" aria-checked={priority === p} class={[`p-${p}`, { on: priority === p }]}
            onclick={() => (priority = p)}>{p}</button>
        {/each}
      </div>
    </fieldset>

    {#if task}
      <label>
        Status
        <select bind:value={status}>
          {#each TASK_STATUSES as s (s)}<option value={s}>{s}</option>{/each}
        </select>
      </label>
    {/if}

    <div class="field">
      <div class="label-row">
        <label for="tf-case">Processo</label>
        <button type="button" class="add-link" onclick={() => (caseOpen = true)}>+ Novo processo</button>
      </div>
      <CasePicker id="tf-case" bind:value={caseId} selectedLabel={caseLabel}
        onpick={(it) => {
          caseLabel = it?.label ?? "";
          if (it?.clientId) { clientId = it.clientId; clientName = it.clientName ?? ""; }
        }} />
    </div>

    <div class="field">
      <div class="label-row">
        <label for="tf-client">Cliente</label>
        {#if !caseId}<button type="button" class="add-link" onclick={() => (clientOpen = true)}>+ Novo cliente</button>{/if}
      </div>
      {#if caseId}
        <input id="tf-client" value={clientName} disabled title="Definido pelo processo" />
        <span class="hint">Definido pelo processo.</span>
      {:else}
        <ClientPicker id="tf-client" bind:value={clientId} selectedName={clientName} clearable
          onpick={(it) => (clientName = it?.label ?? "")} />
      {/if}
    </div>

    <label>
      Responsável
      <select bind:value={assignedTo}>
        <option value={null}>—</option>
        {#each lawyers as l (l.id)}<option value={l.id}>{l.name}</option>{/each}
      </select>
    </label>

    <label>
      Detalhes
      <textarea bind:value={description} rows="3" maxlength="5000"></textarea>
    </label>
  </form>

  {#snippet footer()}
    {#if task}<button type="button" class="ghost danger" onclick={remove}>Excluir</button>{/if}
    <span class="kbd-hint muted"><kbd>Ctrl+Enter</kbd> salva</span>
    <button type="button" onclick={() => (open = false)}>Cancelar</button>
    <button type="submit" form="task-form" class="primary" disabled={saving}>
      {saving ? "Salvando…" : task ? "Salvar" : "Criar tarefa"}
    </button>
  {/snippet}
</SlideOver>

<CaseForm bind:open={caseOpen} presetClient={clientId ? { id: clientId, name: clientName } : null}
  onsaved={(k) => {
    caseId = k.id;
    caseLabel = k.number ? formatCaseNumber(k.number) : [k.area, k.court].filter(Boolean).join(" — ") || "Processo sem número";
    clientId = k.client_id;
    clientName = k.client_name;
  }} />
<ClientForm bind:open={clientOpen} onsaved={(c) => { clientId = c.id; clientName = c.name; }} />

<style>
  form { display: grid; gap: 1rem; }
  .req { color: var(--danger); }
  .field { display: grid; gap: 0.3rem; }
  .row { display: grid; grid-template-columns: 9.5rem 1fr; gap: 0.75rem; align-items: end; }
  .row.time { grid-template-columns: 9.5rem 1fr; align-items: start; }
  .quick { display: flex; gap: 0.3rem; flex-wrap: wrap; padding-bottom: 2px; }
  .quick button { padding: 0.3rem 0.55rem; font-size: 0.85rem; }
  fieldset { border: none; padding: 0; margin: 0; }
  legend { font-size: 0.9rem; font-weight: 500; margin-bottom: 0.3rem; }
  .seg { display: grid; grid-template-columns: repeat(4, 1fr); gap: 3px; border: 1px solid var(--border); border-radius: var(--radius); padding: 3px; }
  .seg button { border: none; justify-content: center; background: transparent; padding: 0.35rem; font-size: 0.9rem; }
  .seg button.on { font-weight: 650; color: #fff; }
  .seg .p-Baixa.on { background: #6b7280; }
  .seg .p-Média.on { background: #2563eb; }
  .seg .p-Alta.on { background: #c2410c; }
  .seg .p-Urgente.on { background: #b91c1c; }
  .danger { color: var(--danger); }
  .kbd-hint { margin-right: auto; font-size: 0.82rem; align-self: center; }
  textarea { resize: vertical; }
  input:disabled { opacity: 0.7; }
</style>
