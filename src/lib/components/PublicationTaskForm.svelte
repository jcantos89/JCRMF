<script lang="ts">
  // "Transformar em tarefa": prazo em dias úteis contado da publicação → vencimento e urgência sugerida.
  import { api, errorMessage, type Lawyer, type Publication, type Task, type TaskInput } from "../api";
  import { formatCaseNumber } from "../documents";
  import { formatDate, todayISO } from "../format";
  import { businessDaysLeft, COMMON_DEADLINES, deadlineFrom, suggestPriority } from "../prazos";
  import { PRIORITIES } from "../tasks";
  import { toast } from "../toast.svelte";
  import { ui } from "../ui.svelte";
  import CasePicker from "./CasePicker.svelte";
  import ClientPicker from "./ClientPicker.svelte";
  import DateInput from "./DateInput.svelte";
  import SlideOver from "./SlideOver.svelte";

  let {
    open = $bindable(false),
    pub = null,
    onsaved,
  }: { open: boolean; pub?: Publication | null; onsaved?: (t: Task) => void } = $props();

  let title = $state("");
  let description = $state("");
  let days = $state<number | null>(15);
  let custom = $state(false);
  let due = $state("");
  let dueErr = $state("");
  let priority = $state("Média");
  let priorityTouched = $state(false);
  let caseId = $state<number | null>(null);
  let caseLabel = $state("");
  let clientId = $state<number | null>(null);
  let clientName = $state("");
  let assignedTo = $state<number | null>(null);
  let lawyers = $state<Lawyer[]>([]);
  let saving = $state(false);
  let submitted = $state(false);
  const today = todayISO();

  function defaultTitle(p: Publication) {
    const what = p.kind?.toLowerCase().startsWith("intima") ? "Cumprir intimação" : `Verificar ${p.kind?.toLowerCase() ?? "publicação"}`;
    return `${what}${p.doc_type ? ` (${p.doc_type.toLowerCase()})` : ""}${p.court ? ` — ${p.court}` : ""}`;
  }

  function defaultDescription(p: Publication) {
    const head = [
      `Publicação no DJEN em ${formatDate(p.date)}${p.court ? ` — ${p.court}` : ""}${p.organ ? `, ${p.organ}` : ""}.`,
      p.case_number ? `Processo ${formatCaseNumber(p.case_number)}${p.class_name ? ` (${p.class_name})` : ""}.` : "",
    ].filter(Boolean).join("\n");
    const text = p.text.length > 3000 ? `${p.text.slice(0, 3000)}…` : p.text;
    return `${head}\n\n${text}`.slice(0, 5000);
  }

  $effect(() => {
    if (!open || !pub) return;
    const p = pub;
    title = defaultTitle(p).slice(0, 200);
    description = defaultDescription(p);
    days = 15;
    custom = false;
    priorityTouched = false;
    caseId = p.case_id;
    caseLabel = p.case_id && p.case_number ? formatCaseNumber(p.case_number) : "";
    clientId = p.client_id;
    clientName = p.client_name ?? "";
    assignedTo = null;
    submitted = false;
    api.lawyers.list().then((l) => {
      lawyers = l;
      // advogado do escritório intimado nesta publicação
      assignedTo = l.find((x) => p.lawyers.includes(x.name))?.id ?? null;
    }).catch(() => (lawyers = []));
  });

  const deadline = $derived(pub && days && days > 0 ? deadlineFrom(pub.date, days) : null);
  // novo prazo escolhido → recalcula o vencimento
  $effect(() => {
    if (deadline) due = deadline.due;
  });
  const left = $derived(due ? businessDaysLeft(today, due) : null);
  const suggested = $derived(left === null ? null : suggestPriority(left));
  $effect(() => {
    if (suggested && !priorityTouched) priority = suggested;
  });

  function pickDays(n: number | null) {
    custom = n === null;
    days = n;
    if (custom) setTimeout(() => document.getElementById("ptf-days")?.focus());
  }

  const leftLabel = $derived.by(() => {
    if (left === null) return "";
    if (left < 0) return `vencido há ${-left} dia${left < -1 ? "s" : ""} úte${left < -1 ? "is" : "il"}`;
    if (left === 0) return "vence hoje";
    return `faltam ${left} dia${left > 1 ? "s" : ""} úte${left > 1 ? "is" : "il"}`;
  });

  const titleErr = $derived(title.trim() ? "" : "Informe o título.");
  const daysErr = $derived(days === null || !Number.isInteger(days) || days < 1 || days > 365 ? "Informe de 1 a 365 dias úteis." : "");

  async function submit(e?: Event) {
    e?.preventDefault();
    submitted = true;
    if (!pub) return;
    if (titleErr) return document.getElementById("ptf-title")?.focus();
    if (custom && daysErr) return document.getElementById("ptf-days")?.focus();
    if (dueErr || !due) return document.getElementById("ptf-due")?.focus();
    const input: TaskInput = {
      title,
      description: description.trim() || null,
      due_date: due,
      due_time: null,
      reminder_minutes: null,
      priority,
      status: "Pendente",
      case_id: caseId,
      client_id: clientId,
      assigned_to: assignedTo,
    };
    saving = true;
    try {
      const t = await api.publications.createTask(pub.id, input);
      toast("Tarefa criada a partir da publicação.");
      open = false;
      ui.dataChanged();
      onsaved?.(t);
    } catch (err) {
      toast(errorMessage(err), "error");
    } finally {
      saving = false;
    }
  }
</script>

<SlideOver bind:open title="Transformar em tarefa" onsubmitshortcut={() => submit()}>
  {#if pub}
    <form id="pub-task-form" onsubmit={submit} novalidate>
      <label>
        <span>Tarefa <span class="req" aria-hidden="true">*</span></span>
        <input id="ptf-title" bind:value={title} maxlength="200" aria-invalid={submitted && !!titleErr} autocomplete="off" />
        {#if submitted && titleErr}<span class="err">{titleErr}</span>{/if}
      </label>

      <fieldset>
        <legend>Prazo processual (dias úteis)</legend>
        <div class="seg days" role="radiogroup" aria-label="Prazo em dias úteis">
          {#each COMMON_DEADLINES as n (n)}
            <button type="button" role="radio" aria-checked={!custom && days === n} class={{ on: !custom && days === n }}
              data-autofocus={n === 15 ? true : undefined} onclick={() => pickDays(n)}>{n} dias</button>
          {/each}
          <button type="button" role="radio" aria-checked={custom} class={{ on: custom }} onclick={() => pickDays(null)}>Outro</button>
        </div>
        {#if custom}
          <label class="inline">
            <input id="ptf-days" type="number" min="1" max="365" step="1" inputmode="numeric"
              value={days ?? ""} oninput={(e) => (days = e.currentTarget.value ? Number(e.currentTarget.value) : null)}
              aria-invalid={!!daysErr} />
            <span>dias úteis</span>
          </label>
          {#if daysErr}<span class="err">{daysErr}</span>{/if}
        {/if}
      </fieldset>

      {#if deadline}
        <p class="calc">
          Disponibilizada em <strong>{formatDate(pub.date)}</strong> · publicada em <strong>{formatDate(deadline.published)}</strong> ·
          o prazo começa em <strong>{formatDate(deadline.start)}</strong> e vence em <strong>{formatDate(deadline.due)}</strong>.
          <span class="muted">Estimativa: considera fins de semana, feriados nacionais e o recesso de 20/12 a 20/01. Confira feriados locais e suspensões do tribunal.</span>
        </p>
      {/if}

      <div class="row">
        <label>
          <span class="nowrap">Vencimento <span class="req" aria-hidden="true">*</span></span>
          <DateInput id="ptf-due" bind:value={due} bind:error={dueErr} />
          {#if dueErr}<span class="err">{dueErr}</span>{:else if submitted && !due}<span class="err">Informe o vencimento.</span>{/if}
        </label>
        <p class={["left", { late: left !== null && left <= 2 }]}>{leftLabel}</p>
      </div>

      <fieldset>
        <legend>Urgência {#if suggested}<span class="muted sug">· sugerida: {suggested}</span>{/if}</legend>
        <div class="seg" role="radiogroup" aria-label="Urgência">
          {#each PRIORITIES as p (p)}
            <button type="button" role="radio" aria-checked={priority === p} class={[`p-${p}`, { on: priority === p }]}
              onclick={() => { priority = p; priorityTouched = true; }}>{p}</button>
          {/each}
        </div>
      </fieldset>

      <label>
        Processo
        <CasePicker bind:value={caseId} selectedLabel={caseLabel}
          onpick={(it) => {
            caseLabel = it?.label ?? "";
            if (it?.clientId) { clientId = it.clientId; clientName = it.clientName ?? ""; }
          }} />
        {#if !pub.case_id && pub.case_number}
          <span class="hint">O processo {formatCaseNumber(pub.case_number)} não está cadastrado. Escolha um processo ou deixe em branco.</span>
        {/if}
      </label>
      <label>
        Cliente
        {#if caseId}
          <input value={clientName} disabled title="Definido pelo processo" />
        {:else}
          <ClientPicker bind:value={clientId} selectedName={clientName} clearable
            onpick={(it) => (clientName = it?.label ?? "")} />
        {/if}
      </label>
      <label>
        Responsável
        <select bind:value={assignedTo}>
          <option value={null}>—</option>
          {#each lawyers as l (l.id)}<option value={l.id}>{l.name}</option>{/each}
        </select>
      </label>
      <label>
        Detalhes
        <textarea bind:value={description} rows="6" maxlength="5000"></textarea>
      </label>
    </form>
  {/if}
  {#snippet footer()}
    <span class="kbd-hint muted"><kbd>Ctrl+Enter</kbd> cria</span>
    <button type="button" onclick={() => (open = false)}>Cancelar</button>
    <button type="submit" form="pub-task-form" class="primary" disabled={saving}>
      {saving ? "Criando…" : "Criar tarefa pendente"}
    </button>
  {/snippet}
</SlideOver>

<style>
  form { display: grid; gap: 1rem; }
  .req { color: var(--danger); }
  fieldset { border: none; padding: 0; margin: 0; display: grid; gap: 0.4rem; }
  legend { font-size: 0.9rem; font-weight: 500; margin-bottom: 0.3rem; }
  .sug { font-weight: 400; font-size: 0.85rem; }
  .seg { display: grid; grid-template-columns: repeat(4, 1fr); gap: 3px; border: 1px solid var(--border); border-radius: var(--radius); padding: 3px; }
  .seg.days { grid-template-columns: repeat(5, 1fr); }
  .seg button { border: none; justify-content: center; background: transparent; padding: 0.35rem; font-size: 0.9rem; }
  .seg button.on { font-weight: 650; color: #fff; background: var(--accent); }
  .seg .p-Baixa.on { background: #6b7280; }
  .seg .p-Média.on { background: #2563eb; }
  .seg .p-Alta.on { background: #c2410c; }
  .seg .p-Urgente.on { background: #b91c1c; }
  .inline { display: flex; align-items: center; gap: 0.5rem; font-weight: 400; }
  .inline input { width: 6rem; }
  .calc { margin: 0; font-size: 0.88rem; line-height: 1.5; background: var(--surface-2); border-radius: var(--radius); padding: 0.6rem 0.75rem; }
  .calc .muted { display: block; font-size: 0.8rem; margin-top: 0.25rem; }
  .row { display: grid; grid-template-columns: 9.5rem 1fr; gap: 0.75rem; align-items: end; }
  .left { margin: 0 0 0.55rem; font-size: 0.88rem; color: var(--text-muted); }
  .left.late { color: var(--danger); font-weight: 600; }
  .nowrap { white-space: nowrap; }
  .hint { font-size: 0.82rem; color: var(--text-muted); }
  .kbd-hint { margin-right: auto; font-size: 0.82rem; align-self: center; }
  textarea { resize: vertical; }
  input:disabled { opacity: 0.7; }
</style>
