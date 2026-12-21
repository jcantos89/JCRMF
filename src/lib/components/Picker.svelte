<script lang="ts">
  // Combobox genérico com busca assíncrona (↑ ↓ Enter Esc). Base de ClientPicker e CasePicker.
  export interface PickerItem {
    id: number;
    label: string;
    hint?: string;
  }

  let {
    value = $bindable(null),
    selectedLabel = "",
    search,
    placeholder = "Digite para buscar…",
    empty = "Nada encontrado.",
    id,
    invalid = false,
    clearable = false,
    onpick,
  }: {
    value: number | null;
    selectedLabel?: string;
    search: (q: string) => Promise<PickerItem[]>;
    placeholder?: string;
    empty?: string;
    id?: string;
    invalid?: boolean;
    clearable?: boolean;
    onpick?: (item: PickerItem | null) => void;
  } = $props();

  let text = $state("");
  let open = $state(false);
  let items = $state<PickerItem[]>([]);
  let active = $state(0);
  const listId = `pk-${Math.random().toString(36).slice(2, 8)}`;

  $effect(() => {
    text = selectedLabel;
  });

  let seq = 0;
  async function run(q: string) {
    const my = ++seq;
    try {
      const r = (await search(q)).slice(0, 8);
      if (my === seq) {
        items = r;
        active = 0;
      }
    } catch {
      if (my === seq) items = [];
    }
  }

  let timer: ReturnType<typeof setTimeout> | undefined;
  function oninput(e: Event & { currentTarget: HTMLInputElement }) {
    text = e.currentTarget.value;
    if (value !== null) {
      value = null;
      onpick?.(null);
    }
    open = true;
    clearTimeout(timer);
    timer = setTimeout(() => run(text), 120);
  }

  function choose(it: PickerItem) {
    value = it.id;
    text = it.label;
    open = false;
    onpick?.(it);
  }

  function clear() {
    value = null;
    text = "";
    onpick?.(null);
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.key === "ArrowDown") {
      if (!open) { open = true; run(text); }
      else active = Math.min(active + 1, items.length - 1);
      e.preventDefault();
    } else if (e.key === "ArrowUp") {
      active = Math.max(active - 1, 0);
      e.preventDefault();
    } else if (e.key === "Enter" && open && items[active]) {
      choose(items[active]);
      e.preventDefault();
    } else if (e.key === "Escape" && open) {
      open = false;
      e.preventDefault();
      e.stopPropagation();
    }
  }
</script>

<div class="picker">
  <input
    {id}
    value={text}
    {oninput}
    {onkeydown}
    onfocus={() => { if (value === null) { open = true; run(text); } }}
    onblur={() => setTimeout(() => (open = false), 150)}
    role="combobox"
    aria-expanded={open}
    aria-controls={listId}
    aria-autocomplete="list"
    aria-activedescendant={open && items[active] ? `${listId}-${items[active].id}` : undefined}
    aria-invalid={invalid}
    {placeholder}
    autocomplete="off"
  />
  {#if clearable && value !== null}
    <button type="button" class="clear" aria-label="Remover seleção" onclick={clear}>×</button>
  {/if}
  {#if open}
    <ul id={listId} role="listbox">
      {#each items as it, i (it.id)}
        <li id={`${listId}-${it.id}`} role="option" aria-selected={i === active} class={{ active: i === active }}
          onmousedown={(e) => { e.preventDefault(); choose(it); }} onmousemove={() => (active = i)}>
          <span class="label">{it.label}</span>{#if it.hint}<span class="muted">{it.hint}</span>{/if}
        </li>
      {:else}
        <li class="none muted">{empty}</li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .picker { position: relative; }
  .clear { position: absolute; right: 0.3rem; top: 50%; transform: translateY(-50%); border: none; background: transparent; padding: 0.1rem 0.45rem; font-size: 1.1rem; color: var(--text-muted); }
  ul {
    position: absolute; z-index: 5; left: 0; right: 0; top: calc(100% + 4px); margin: 0; padding: 0.3rem;
    list-style: none; background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius);
    box-shadow: var(--shadow); max-height: 260px; overflow: auto;
  }
  li { display: flex; justify-content: space-between; gap: 0.75rem; padding: 0.45rem 0.6rem; border-radius: 6px; cursor: pointer; font-weight: 400; }
  li.active { background: color-mix(in srgb, var(--accent) 14%, transparent); }
  .label { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  li .muted { font-size: 0.85rem; white-space: nowrap; }
  .none { cursor: default; }
</style>
