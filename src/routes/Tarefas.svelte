<script lang="ts">
  import { api, errorMessage, type Lawyer, type Task } from "../lib/api";
  import Badge from "../lib/components/Badge.svelte";
  import EmptyState from "../lib/components/EmptyState.svelte";
  import Icon from "../lib/components/Icon.svelte";
  import TaskForm from "../lib/components/TaskForm.svelte";
  import TaskItem from "../lib/components/TaskItem.svelte";
  import { formatCaseNumber } from "../lib/documents";
  import { todayISO } from "../lib/format";
  import { dueLabel, bucketOf, groupTasks, PRIORITIES, TASK_STATUSES, type TaskStatus } from "../lib/tasks";
  import { toast } from "../lib/toast.svelte";
  import { ui } from "../lib/ui.svelte";

  type View = "lista" | "quadro";
  let view = $state<View>((localStorage.getItem("lawcrm.tasks.view") as View) || "lista");
  $effect(() => localStorage.setItem("lawcrm.tasks.view", view));

  let query = $state("");
  let priority = $state<string | null>(null);
  let assignedTo = $state<number | null>(null);
  let showDone = $state(false);
  let tasks = $state<Task[]>([]);
  let lawyers = $state<Lawyer[]>([]);
  let loading = $state(true);
  let hasAny = $state(true);
  let editOpen = $state(false);
  let editing = $state<Task | null>(null);
  let searchEl = $state<HTMLInputElement>();
  const today = todayISO();

  api.lawyers.list().then((l) => (lawyers = l)).catch(() => {});

  async function load() {
    try {
      tasks = await api.tasks.list({
        query, priority, assigned_to: assignedTo, include_done: showDone || view === "quadro",
      });
      if (!query && !priority && !assignedTo) {
        hasAny = tasks.length > 0 || (await api.tasks.list({ include_done: true })).length > 0;
      }
    } catch (e) {
      toast(errorMessage(e), "error");
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    void [priority, assignedTo, showDone, view, ui.dataVersion];
    const t = setTimeout(load, query ? 150 : 0);
    return () => clearTimeout(t);
  });

  $effect(() => {
    const r = ui.newRequest;
    if (r && r.section === "tarefas") {
      ui.newRequest = null;
      ui.quickTaskOpen = true;
    }
  });

  function edit(t: Task) {
    editing = t;
    editOpen = true;
  }

  const groups = $derived(groupTasks(tasks, today));
  const counts = $derived({
    atrasadas: tasks.filter((t) => bucketOf(t, today) === "atrasadas").length,
    hoje: tasks.filter((t) => bucketOf(t, today) === "hoje").length,
  });

  // ↑/↓ navega entre tarefas da lista
  function listKeys(e: KeyboardEvent) {
    if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
    const items = [...document.querySelectorAll<HTMLElement>("li.task .body")];
    const i = items.indexOf(document.activeElement as HTMLElement);
    if (i < 0) return;
    e.preventDefault();
    items[Math.max(0, Math.min(items.length - 1, i + (e.key === "ArrowDown" ? 1 : -1)))]?.focus();
  }

  function onPageKey(e: KeyboardEvent) {
    const t = e.target as HTMLElement;
    if (e.key === "/" && !["INPUT", "TEXTAREA", "SELECT"].includes(t.tagName)) {
      e.preventDefault();
      searchEl?.focus();
    }
  }

  // ---- quadro (kanban)
  // Arrastar com Pointer Events (não usa HTML5 DnD: no Tauri/Windows o webview intercepta drag-and-drop).
  const colItems = (col: string) => tasks.filter((t) => t.status === col);
  let drag = $state<{ id: number; x: number; y: number; dx: number; dy: number; active: boolean } | null>(null);
  let dropCol = $state<string | null>(null);

  function pointerDown(t: Task, e: PointerEvent) {
    if (e.button !== 0 || (e.target as HTMLElement).closest("button")) return;
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    drag = { id: t.id, x: e.clientX, y: e.clientY, dx: e.clientX - r.left, dy: e.clientY - r.top, active: false };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }

  function pointerMove(e: PointerEvent) {
    if (!drag) return;
    if (!drag.active && Math.hypot(e.clientX - drag.x, e.clientY - drag.y) < 6) return;
    drag = { ...drag, x: e.clientX, y: e.clientY, active: true };
    const el = document.elementsFromPoint(e.clientX, e.clientY).find((n) => (n as HTMLElement).dataset?.col);
    dropCol = (el as HTMLElement | undefined)?.dataset.col ?? null;
  }

  function pointerUp() {
    if (drag?.active && dropCol) {
      const t = tasks.find((x) => x.id === drag!.id);
      if (t) move(t, dropCol as TaskStatus);
    }
    drag = null;
    dropCol = null;
  }

  async function move(t: Task, status: TaskStatus) {
    if (t.status === status) return;
    const prev = t.status;
    t.status = status; // otimista
    try {
      await api.tasks.setStatus(t.id, status);
      ui.dataChanged();
    } catch (e) {
      t.status = prev;
      toast(errorMessage(e), "error");
    }
  }

  function cardKeys(t: Task) {
    return (e: KeyboardEvent) => {
      const i = TASK_STATUSES.indexOf(t.status as TaskStatus);
      if (e.key === "ArrowRight" && i < 2) { e.preventDefault(); move(t, TASK_STATUSES[i + 1]); }
      else if (e.key === "ArrowLeft" && i > 0) { e.preventDefault(); move(t, TASK_STATUSES[i - 1]); }
      else if (e.key === "Enter") { e.preventDefault(); edit(t); }
    };
  }
</script>

<svelte:window onkeydown={onPageKey} />

<div class="page">
  <div class="page-head">
    <div>
      <h1>Tarefas</h1>
      <p class="muted">
        {#if counts.atrasadas}<strong class="late">{counts.atrasadas} atrasada{counts.atrasadas > 1 ? "s" : ""}</strong> · {/if}
        {counts.hoje} para hoje
      </p>
    </div>
    <button class="primary" onclick={() => (ui.quickTaskOpen = true)} aria-keyshortcuts="Control+Shift+T Control+N">
      <Icon name="plus" size={16} />Nova tarefa
    </button>
  </div>

  {#if !loading && !hasAny}
    <div class="card">
      <EmptyState icon="check" title="Tudo em dia por aqui"
        text="Crie tarefas de qualquer tela com Ctrl+Shift+T. Prazos de hoje e atrasados aparecem em destaque."
        action="Nova tarefa" onaction={() => (ui.quickTaskOpen = true)} />
    </div>
  {:else}
    <div class="toolbar">
      <div class="search">
        <Icon name="search" size={16} />
        <input bind:this={searchEl} bind:value={query} type="search" placeholder="Buscar tarefa ou cliente…"
          aria-label="Buscar tarefas" />
        <kbd aria-hidden="true">/</kbd>
      </div>
      <select bind:value={priority} aria-label="Prioridade" class="sel">
        <option value={null}>Todas as prioridades</option>
        {#each PRIORITIES as p (p)}<option value={p}>{p}</option>{/each}
      </select>
      {#if lawyers.length}
        <select bind:value={assignedTo} aria-label="Responsável" class="sel">
          <option value={null}>Todos os responsáveis</option>
          {#each lawyers as l (l.id)}<option value={l.id}>{l.name}</option>{/each}
        </select>
      {/if}
      {#if view === "lista"}
        <label class="toggle"><input type="checkbox" bind:checked={showDone} /> Concluídas</label>
      {/if}
      <div class="views" role="group" aria-label="Visualização">
        <button class={{ on: view === "lista" }} aria-pressed={view === "lista"} onclick={() => (view = "lista")}>Lista</button>
        <button class={{ on: view === "quadro" }} aria-pressed={view === "quadro"} onclick={() => (view = "quadro")}>Quadro</button>
      </div>
    </div>

    {#if loading}
      <p class="muted">Carregando…</p>
    {:else if view === "lista"}
      {#if groups.length === 0}
        <div class="card"><p class="muted">Nenhuma tarefa encontrada.</p></div>
      {:else}
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div class="groups" onkeydown={listKeys}>
          {#each groups as g (g.bucket)}
            <section class={["group", g.bucket]}>
              <h2>{g.label} <span class="count">{g.items.length}</span></h2>
              <ul class="card list">
                {#each g.items as t (t.id)}
                  <TaskItem task={t} {today} onedit={edit} />
                {/each}
              </ul>
            </section>
          {/each}
          <p class="muted hint"><kbd>↑</kbd><kbd>↓</kbd> navega · <kbd>Espaço</kbd> conclui · <kbd>Enter</kbd> abre</p>
        </div>
      {/if}
    {:else}
      <div class="board">
        {#each TASK_STATUSES as col (col)}
          <section class={["col", { over: dropCol === col }]} aria-label={col} data-col={col}>
            <h2>{col} <span class="count">{colItems(col).length}</span></h2>
            {#each colItems(col) as t (t.id)}
              <div class={["kcard", bucketOf(t, today), { dragging: drag?.active && drag.id === t.id }]} tabindex="0" role="button"
                style={drag?.active && drag.id === t.id
                  ? `position: fixed; left: ${drag.x - drag.dx}px; top: ${drag.y - drag.dy}px; width: 300px; z-index: 30; pointer-events: none;`
                  : undefined}
                onpointerdown={(e) => pointerDown(t, e)} onpointermove={pointerMove} onpointerup={pointerUp}
                onpointercancel={pointerUp}
                aria-label={`${t.title}. Setas ← → mudam o status.`}
                onkeydown={cardKeys(t)} ondblclick={() => edit(t)}>
                <div class="ktitle">{t.title}</div>
                {#if t.case_number || t.client_name}
                  <div class="kmeta muted">{t.case_number ? formatCaseNumber(t.case_number) : t.client_name}</div>
                {/if}
                <div class="kfoot">
                  <span class={["due", bucketOf(t, today)]}>{dueLabel(t.due_date, t.status, today)}</span>
                  {#if t.priority !== "Média" && t.priority !== "Baixa"}<Badge label={t.priority} />{/if}
                  <button class="ghost kedit" onclick={() => edit(t)} aria-label={`Editar ${t.title}`}>Abrir</button>
                </div>
              </div>
            {:else}
              <p class="muted empty">Arraste tarefas para cá.</p>
            {/each}
          </section>
        {/each}
      </div>
      <p class="muted hint">Arraste os cartões, ou selecione um cartão e use <kbd>←</kbd> <kbd>→</kbd>.</p>
    {/if}
  {/if}
</div>

<TaskForm bind:open={editOpen} task={editing} />

<style>
  .late { color: var(--danger); }
  .toolbar { display: flex; flex-wrap: wrap; gap: 0.75rem; align-items: center; margin-bottom: 1rem; }
  .search {
    flex: 1; min-width: 240px; display: flex; align-items: center; gap: 0.5rem;
    background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius); padding: 0 0.65rem;
    color: var(--text-muted);
  }
  .search:focus-within { outline: 2px solid var(--accent); }
  .search input { border: none; padding: 0.5rem 0; background: transparent; }
  .search input:focus { outline: none; }
  .sel { width: auto; }
  .toggle { display: flex; align-items: center; gap: 0.4rem; font-weight: 400; cursor: pointer; }
  .toggle input { width: auto; }
  .views { display: flex; border: 1px solid var(--border); border-radius: var(--radius); padding: 2px; gap: 2px; }
  .views button { border: none; padding: 0.3rem 0.8rem; background: transparent; }
  .views button.on { background: var(--accent); color: var(--accent-fg); font-weight: 600; }
  .groups { display: grid; gap: 1.1rem; }
  .group h2 { font-size: 0.8rem; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-muted); margin-bottom: 0.45rem; display: flex; gap: 0.4rem; align-items: center; }
  .group.atrasadas h2 { color: var(--danger); }
  .group.hoje h2 { color: var(--warning); }
  .count { background: var(--surface-2); border-radius: 999px; padding: 0 0.45rem; font-size: 0.78rem; color: var(--text-muted); }
  .list { list-style: none; margin: 0; padding: 0; overflow: hidden; }
  .hint { font-size: 0.82rem; margin: 0.4rem 0 0; }
  .hint kbd { margin: 0 0.1rem; }
  .board { user-select: none; -webkit-user-select: none; display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 1rem; align-items: start; }
  .col { background: var(--surface-2); border-radius: 10px; padding: 0.7rem; min-height: 200px; display: grid; gap: 0.55rem; align-content: start; border: 2px dashed transparent; }
  .col.over { border-color: var(--accent); }
  .col h2 { font-size: 0.85rem; display: flex; gap: 0.4rem; align-items: center; padding: 0 0.2rem 0.2rem; }
  .kcard { background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius); padding: 0.6rem 0.7rem; cursor: grab; display: grid; gap: 0.3rem; border-left: 3px solid transparent; }
  .kcard.atrasadas { border-left-color: var(--danger); }
  .kcard.hoje { border-left-color: var(--warning); }
  .kcard:focus-visible { outline: 2px solid var(--accent); }
  .kcard { touch-action: none; }
  .kcard.dragging { box-shadow: var(--shadow); transform: rotate(1.5deg); cursor: grabbing; }
  .ktitle { font-weight: 500; }
  .kmeta { font-size: 0.82rem; }
  .kfoot { display: flex; align-items: center; gap: 0.4rem; }
  .kedit { margin-left: auto; padding: 0.1rem 0.45rem; font-size: 0.82rem; }
  .due { font-size: 0.82rem; color: var(--text-muted); }
  .due.atrasadas { color: var(--danger); font-weight: 600; }
  .due.hoje { color: var(--warning); font-weight: 600; }
  .empty { font-size: 0.85rem; text-align: center; padding: 1rem 0; margin: 0; }
</style>
