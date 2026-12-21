<script lang="ts">
  import { api, inTauri, type SearchHit } from "../api";
  import { router, SECTIONS, type Section } from "../router.svelte";
  import { ui } from "../ui.svelte";
  import Icon from "./Icon.svelte";

  interface Item {
    id: string;
    label: string;
    hint?: string;
    icon: string;
    run: () => void;
  }

  let query = $state("");
  let active = $state(0);
  let hits = $state<SearchHit[]>([]);
  let input = $state<HTMLInputElement>();

  const newActions: { section: Section; label: string }[] = [
    { section: "clientes", label: "Novo cliente" },
    { section: "processos", label: "Novo processo" },
    { section: "financeiro", label: "Novo lançamento" },
  ];

  const actions: Item[] = [
    ...SECTIONS.map((s) => ({
      id: `go-${s.id}`,
      label: `Ir para ${s.label}`,
      hint: `Alt+${s.key}`,
      icon: s.icon,
      run: () => router.go(s.id),
    })),
    {
      id: "new-task",
      label: "Nova tarefa rápida",
      hint: "Ctrl+Shift+T",
      icon: "plus",
      run: () => (ui.quickTaskOpen = true),
    },
    {
      id: "quit",
      label: "Sair do LawCRM",
      hint: "Ctrl+Q",
      icon: "x",
      run: () => api.quit().catch(() => {}),
    },
    ...newActions.map((a) => ({
      id: `new-${a.section}`,
      label: a.label,
      icon: "plus",
      run: () => {
        if (router.section !== a.section) router.go(a.section);
        ui.requestNew(a.section);
      },
    })),
  ];

  const norm = (s: string) => s.normalize("NFD").replace(/\p{Diacritic}/gu, "").toLowerCase();

  let items = $derived.by<Item[]>(() => {
    const q = norm(query.trim());
    const acts = q ? actions.filter((a) => norm(a.label).includes(q)) : actions;
    const records: Item[] = hits.map((h) => ({
      id: `${h.kind}-${h.id}`,
      label: h.title,
      hint: h.subtitle ?? undefined,
      icon: h.kind === "client" ? "users" : "scale",
      run: () => router.go(h.kind === "client" ? "clientes" : "processos", h.id),
    }));
    return [...records, ...acts];
  });

  // Busca no backend com debounce.
  $effect(() => {
    const q = query.trim();
    if (!q || !inTauri) {
      hits = [];
      return;
    }
    const t = setTimeout(async () => {
      try {
        hits = await api.search(q);
      } catch {
        hits = [];
      }
    }, 120);
    return () => clearTimeout(t);
  });

  $effect(() => {
    void items.length;
    active = 0;
  });

  $effect(() => {
    if (ui.paletteOpen) {
      query = "";
      queueMicrotask(() => input?.focus());
    }
  });

  function close() {
    ui.paletteOpen = false;
  }

  function choose(i: number) {
    const it = items[i];
    if (!it) return;
    close();
    it.run();
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.key === "ArrowDown") { active = (active + 1) % Math.max(items.length, 1); e.preventDefault(); }
    else if (e.key === "ArrowUp") { active = (active - 1 + items.length) % Math.max(items.length, 1); e.preventDefault(); }
    else if (e.key === "Enter") { choose(active); e.preventDefault(); }
    else if (e.key === "Escape") { close(); e.preventDefault(); e.stopPropagation(); }
  }
</script>

{#if ui.paletteOpen}
  <div class="scrim" onclick={close} aria-hidden="true"></div>
  <div class="palette" role="dialog" aria-modal="true" aria-label="Paleta de comandos">
    <div class="field">
      <Icon name="search" />
      <input
        bind:this={input}
        bind:value={query}
        {onkeydown}
        placeholder="Digite um nome, CPF/CNPJ, nº do processo ou ação…"
        role="combobox"
        aria-expanded="true"
        aria-controls="palette-list"
        aria-activedescendant={items[active] ? `pi-${items[active].id}` : undefined}
        autocomplete="off"
        spellcheck="false"
      />
      <kbd>Esc</kbd>
    </div>
    <ul id="palette-list" role="listbox">
      {#each items as it, i (it.id)}
        <li
          id={`pi-${it.id}`}
          role="option"
          aria-selected={i === active}
          class={{ active: i === active }}
          onmousemove={() => (active = i)}
          onclick={() => choose(i)}
          onkeydown={() => {}}
        >
          <Icon name={it.icon} size={16} />
          <span class="label">{it.label}</span>
          {#if it.hint}<span class="hint">{it.hint}</span>{/if}
        </li>
      {:else}
        <li class="none muted">Nada encontrado para “{query}”.</li>
      {/each}
    </ul>
  </div>
{/if}

<style>
  .scrim { position: fixed; inset: 0; background: rgba(0, 0, 0, 0.3); z-index: 80; }
  .palette {
    position: fixed; z-index: 90; top: 12vh; left: 50%; transform: translateX(-50%);
    width: min(640px, 92vw);
    background: var(--surface); border: 1px solid var(--border);
    border-radius: 12px; box-shadow: var(--shadow); overflow: hidden;
  }
  .field { display: flex; align-items: center; gap: 0.6rem; padding: 0.4rem 0.9rem; border-bottom: 1px solid var(--border); color: var(--text-muted); }
  .field input { border: none; padding: 0.7rem 0; font-size: 1.05rem; background: transparent; }
  .field input:focus { outline: none; }
  ul { list-style: none; margin: 0; padding: 0.4rem; max-height: 50vh; overflow: auto; }
  li { display: flex; align-items: center; gap: 0.65rem; padding: 0.55rem 0.7rem; border-radius: var(--radius); cursor: pointer; }
  li.active { background: color-mix(in srgb, var(--accent) 14%, transparent); }
  .label { flex: 1; }
  .hint { color: var(--text-muted); font-size: 0.85rem; }
  .none { cursor: default; }
</style>
