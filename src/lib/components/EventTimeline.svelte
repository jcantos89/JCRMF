<script lang="ts">
  // Linha do tempo de andamentos com criação e edição inline.
  import { api, errorMessage, type CaseEvent } from "../api";
  import { confirmDestructive } from "../confirm.svelte";
  import { formatDate, relativeDays, todayISO } from "../format";
  import { EVENT_KINDS } from "../legal";
  import { toast } from "../toast.svelte";
  import DateInput from "./DateInput.svelte";

  let {
    caseId,
    events,
    onchange,
    composer = $bindable(),
  }: { caseId: number; events: CaseEvent[]; onchange: () => void; composer?: HTMLTextAreaElement } = $props();

  // ---- novo andamento
  let date = $state(todayISO());
  let dateErr = $state("");
  let kind = $state<string>("Despacho");
  let description = $state("");
  let adding = $state(false);

  async function add(e?: Event) {
    e?.preventDefault();
    if (!description.trim()) {
      composer?.focus();
      toast("Descreva o andamento.", "error");
      return;
    }
    if (dateErr || !date) {
      toast(dateErr || "Informe a data.", "error");
      return;
    }
    adding = true;
    try {
      await api.cases.addEvent(caseId, { date, kind, description });
      description = "";
      date = todayISO();
      toast("Andamento registrado.");
      onchange();
      composer?.focus();
    } catch (err) {
      toast(errorMessage(err), "error");
    } finally {
      adding = false;
    }
  }

  // ---- edição inline
  let editingId = $state<number | null>(null);
  let ed = $state({ date: "", kind: "", description: "" });
  let edDateErr = $state("");

  function startEdit(ev: CaseEvent) {
    editingId = ev.id;
    ed = { date: ev.date, kind: ev.kind, description: ev.description };
    queueMicrotask(() => document.getElementById(`ev-edit-${ev.id}`)?.focus());
  }

  async function saveEdit() {
    if (editingId == null) return;
    if (edDateErr) return toast(edDateErr, "error");
    try {
      await api.cases.updateEvent(editingId, ed);
      editingId = null;
      toast("Andamento atualizado.");
      onchange();
    } catch (err) {
      toast(errorMessage(err), "error");
    }
  }

  async function remove(ev: CaseEvent) {
    const ok = await confirmDestructive("Excluir andamento?", `“${ev.kind}” de ${formatDate(ev.date)} será removido.`);
    if (!ok) return;
    try {
      await api.cases.removeEvent(ev.id);
      toast("Andamento excluído.");
      onchange();
    } catch (err) {
      toast(errorMessage(err), "error");
    }
  }

  const submitKeys = (fn: () => void) => (e: KeyboardEvent) => {
    if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
      e.preventDefault();
      fn();
    } else if (e.key === "Escape" && editingId != null) {
      e.preventDefault();
      editingId = null;
    }
  };

  const kindsWith = (k: string) => (EVENT_KINDS as readonly string[]).includes(k) ? EVENT_KINDS : [k, ...EVENT_KINDS];
</script>

<form class="composer card" onsubmit={add}>
  <div class="crow">
    <label class="date">
      <span class="sr-only">Data</span>
      <DateInput bind:value={date} bind:error={dateErr} required />
    </label>
    <label class="kind">
      <span class="sr-only">Tipo</span>
      <select bind:value={kind}>
        {#each EVENT_KINDS as k (k)}<option value={k}>{k}</option>{/each}
      </select>
    </label>
  </div>
  <label>
    <span class="sr-only">Descrição do andamento</span>
    <textarea bind:this={composer} bind:value={description} rows="2" maxlength="5000"
      placeholder="Novo andamento — ex.: Juntada de contestação pela parte ré."
      onkeydown={submitKeys(() => add())}></textarea>
  </label>
  <div class="cfoot">
    <span class="muted hint"><kbd>Ctrl+Enter</kbd> registra · <kbd>H</kbd> na data = hoje</span>
    <button class="primary" type="submit" disabled={adding}>Registrar andamento</button>
  </div>
</form>

{#if events.length === 0}
  <p class="muted empty">Nenhum andamento ainda. Registre o primeiro acima.</p>
{:else}
  <ol class="timeline" aria-label="Andamentos do processo">
    {#each events as ev (ev.id)}
      <li>
        <span class="dot" aria-hidden="true"></span>
        {#if editingId === ev.id}
          <div class="edit">
            <div class="crow">
              <DateInput bind:value={ed.date} bind:error={edDateErr} required aria-label="Data" />
              <select bind:value={ed.kind} aria-label="Tipo">
                {#each kindsWith(ed.kind) as k (k)}<option value={k}>{k}</option>{/each}
              </select>
            </div>
            <textarea id={`ev-edit-${ev.id}`} bind:value={ed.description} rows="3" aria-label="Descrição"
              onkeydown={submitKeys(saveEdit)}></textarea>
            <div class="eactions">
              <button type="button" onclick={() => (editingId = null)}>Cancelar</button>
              <button type="button" class="primary" onclick={saveEdit}>Salvar</button>
            </div>
          </div>
        {:else}
          <div class="head">
            <time datetime={ev.date}>{formatDate(ev.date)}</time>
            <span class="rel muted">{relativeDays(ev.date)}</span>
            <span class="kind-tag">{ev.kind}</span>
            <span class="spacer"></span>
            <button class="ghost small" onclick={() => startEdit(ev)} aria-label={`Editar andamento de ${formatDate(ev.date)}`}>Editar</button>
            <button class="ghost small danger" onclick={() => remove(ev)} aria-label={`Excluir andamento de ${formatDate(ev.date)}`}>Excluir</button>
          </div>
          <p class="desc">{ev.description}</p>
        {/if}
      </li>
    {/each}
  </ol>
{/if}

<style>
  .composer { display: grid; gap: 0.6rem; margin-bottom: 1.25rem; }
  .crow { display: flex; gap: 0.6rem; }
  .date { width: 9rem; flex: none; }
  .kind { flex: 1; }
  textarea { resize: vertical; }
  .cfoot { display: flex; justify-content: space-between; align-items: center; gap: 0.75rem; }
  .hint { font-size: 0.82rem; }
  .empty { padding: 0.5rem 0.25rem; }
  .timeline { list-style: none; margin: 0; padding: 0 0 0 1.1rem; border-left: 2px solid var(--border); margin-left: 0.4rem; }
  li { position: relative; padding: 0 0 1.25rem 0.9rem; }
  .dot { position: absolute; left: -1.62rem; top: 0.35rem; width: 12px; height: 12px; border-radius: 50%; background: var(--surface); border: 3px solid var(--accent); }
  .head { display: flex; align-items: center; gap: 0.6rem; flex-wrap: wrap; }
  time { font-weight: 650; font-variant-numeric: tabular-nums; }
  .rel { font-size: 0.85rem; }
  .kind-tag { font-size: 0.8rem; font-weight: 600; padding: 0.05rem 0.5rem; border-radius: 999px; background: color-mix(in srgb, var(--accent) 14%, transparent); color: var(--accent); }
  .spacer { flex: 1; }
  .small { padding: 0.15rem 0.5rem; font-size: 0.85rem; opacity: 0; }
  li:hover .small, .small:focus-visible { opacity: 1; }
  .danger { color: var(--danger); }
  .desc { margin: 0.3rem 0 0; white-space: pre-wrap; }
  .edit { display: grid; gap: 0.5rem; }
  .edit .crow > :global(input) { width: 9rem; flex: none; }
  .eactions { display: flex; justify-content: flex-end; gap: 0.5rem; }
</style>
