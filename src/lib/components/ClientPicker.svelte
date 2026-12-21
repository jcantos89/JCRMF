<script lang="ts">
  // Combobox de clientes com busca (teclado: ↑ ↓ Enter Esc).
  import { api, type ClientListItem } from "../api";
  import { formatDoc } from "../documents";

  let {
    value = $bindable(null),
    selectedName = "",
    id,
    invalid = false,
  }: { value: number | null; selectedName?: string; id?: string; invalid?: boolean } = $props();

  let text = $state(""); // sincronizado com selectedName pelo efeito abaixo
  let open = $state(false);
  let items = $state<ClientListItem[]>([]);
  let active = $state(0);
  const listId = `cp-${Math.random().toString(36).slice(2, 8)}`;

  $effect(() => {
    text = selectedName;
  });

  async function search(q: string) {
    try {
      items = (await api.clients.list({ query: q })).slice(0, 8);
      active = 0;
    } catch {
      items = [];
    }
  }

  let timer: ReturnType<typeof setTimeout> | undefined;
  function oninput(e: Event & { currentTarget: HTMLInputElement }) {
    text = e.currentTarget.value;
    value = null; // digitou algo novo → precisa escolher de novo
    open = true;
    clearTimeout(timer);
    timer = setTimeout(() => search(text), 120);
  }

  function choose(c: ClientListItem) {
    value = c.id;
    text = c.name;
    open = false;
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.key === "ArrowDown") {
      if (!open) { open = true; search(text); }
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
    onfocus={() => { if (!value) { open = true; search(text); } }}
    onblur={() => setTimeout(() => (open = false), 150)}
    role="combobox"
    aria-expanded={open}
    aria-controls={listId}
    aria-autocomplete="list"
    aria-activedescendant={open && items[active] ? `${listId}-${items[active].id}` : undefined}
    aria-invalid={invalid}
    placeholder="Digite para buscar o cliente…"
    autocomplete="off"
  />
  {#if open}
    <ul id={listId} role="listbox">
      {#each items as c, i (c.id)}
        <li id={`${listId}-${c.id}`} role="option" aria-selected={i === active} class={{ active: i === active }}
          onmousedown={(e) => { e.preventDefault(); choose(c); }} onmousemove={() => (active = i)}>
          <span>{c.name}</span><span class="muted">{formatDoc(c.cpf_cnpj)}</span>
        </li>
      {:else}
        <li class="none muted">Nenhum cliente encontrado.</li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .picker { position: relative; }
  ul {
    position: absolute; z-index: 5; left: 0; right: 0; top: calc(100% + 4px); margin: 0; padding: 0.3rem;
    list-style: none; background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius);
    box-shadow: var(--shadow); max-height: 260px; overflow: auto;
  }
  li { display: flex; justify-content: space-between; gap: 0.75rem; padding: 0.45rem 0.6rem; border-radius: 6px; cursor: pointer; font-weight: 400; }
  li.active { background: color-mix(in srgb, var(--accent) 14%, transparent); }
  li .muted { font-size: 0.85rem; }
  .none { cursor: default; }
</style>
