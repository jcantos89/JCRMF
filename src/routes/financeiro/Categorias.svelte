<script lang="ts">
  // Categorias de receita e despesa. Renomear atualiza os lançamentos existentes; excluir só se não estiver em uso.
  import { tick, untrack } from "svelte";
  import { api, errorMessage, type Category, type Direction } from "../../lib/api";
  import { confirmDestructive } from "../../lib/confirm.svelte";
  import { toast } from "../../lib/toast.svelte";
  import { ui } from "../../lib/ui.svelte";

  let categories = $state<Category[]>([]);
  let editingId = $state<number | null>(null);
  let editName = $state("");
  let newName = $state<Record<Direction, string>>({ in: "", out: "" });

  async function load() {
    try {
      categories = await api.finance.categories();
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }

  $effect(() => {
    void ui.dataVersion;
    untrack(load);
  });

  const isSystem = (c: Category) => c.direction === "in" && c.name === "Honorários";

  const COLS: { dir: Direction; title: string }[] = [
    { dir: "in", title: "Receitas" },
    { dir: "out", title: "Despesas" },
  ];

  async function startEdit(c: Category) {
    editingId = c.id;
    editName = c.name;
    await tick();
    document.getElementById(`cat-edit-${c.id}`)?.focus();
  }

  async function saveEdit(c: Category) {
    if (editName.trim() === c.name) return (editingId = null);
    try {
      await api.finance.updateCategory(c.id, { name: editName, direction: c.direction });
      toast(c.usage ? `Categoria renomeada em ${c.usage} lançamento(s).` : "Categoria renomeada.");
      editingId = null;
      ui.dataChanged();
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }

  async function add(dir: Direction, e: Event) {
    e.preventDefault();
    if (!newName[dir].trim()) return;
    try {
      await api.finance.createCategory({ name: newName[dir], direction: dir });
      toast("Categoria criada.");
      newName[dir] = "";
      ui.dataChanged();
    } catch (err) {
      toast(errorMessage(err), "error");
    }
  }

  async function remove(c: Category) {
    if (!(await confirmDestructive("Excluir categoria?", `“${c.name}” será excluída.`))) return;
    try {
      await api.finance.removeCategory(c.id);
      toast("Categoria excluída.");
      ui.dataChanged();
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }

  function editKeys(c: Category) {
    return (e: KeyboardEvent) => {
      if (e.key === "Enter") { e.preventDefault(); saveEdit(c); }
      else if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); editingId = null; }
    };
  }
</script>

<div class="cols">
  {#each COLS as col (col.dir)}
    <section class="card">
      <h2 class={col.dir}>{col.title}</h2>
      <ul>
        {#each categories.filter((c) => c.direction === col.dir) as c (c.id)}
          <li>
            {#if editingId === c.id}
              <input id={`cat-edit-${c.id}`} bind:value={editName} maxlength="60" onkeydown={editKeys(c)}
                aria-label="Novo nome da categoria" />
              <button class="primary" onclick={() => saveEdit(c)}>Salvar</button>
              <button class="ghost" onclick={() => (editingId = null)}>Cancelar</button>
            {:else}
              <span class="name">{c.name}</span>
              <span class="muted use">{c.usage ? `${c.usage} lanç.` : "sem uso"}</span>
              {#if isSystem(c)}
                <span class="sys" title="Usada no indicador de honorários; não pode ser renomeada nem excluída.">sistema</span>
              {:else}
                <button class="ghost" onclick={() => startEdit(c)} aria-label={`Renomear ${c.name}`}>Renomear</button>
                <button class="ghost danger" onclick={() => remove(c)} disabled={c.usage > 0}
                  title={c.usage ? "Em uso — não pode ser excluída" : undefined} aria-label={`Excluir ${c.name}`}>Excluir</button>
              {/if}
            {/if}
          </li>
        {/each}
      </ul>
      <form class="add" onsubmit={(e) => add(col.dir, e)}>
        <input bind:value={newName[col.dir]} maxlength="60" placeholder={`Nova categoria de ${col.title.toLowerCase()}…`}
          aria-label={`Nova categoria de ${col.title.toLowerCase()}`} />
        <button type="submit" disabled={!newName[col.dir].trim()}>Adicionar</button>
      </form>
    </section>
  {/each}
</div>
<p class="muted hint">Renomear uma categoria atualiza todos os lançamentos que a usam. Honorários alimentam o indicador de honorários recebidos.</p>

<style>
  .cols { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 1rem; align-items: start; }
  section { padding: 1rem; }
  h2 { font-size: 0.95rem; margin-bottom: 0.6rem; }
  h2.in { color: var(--success); }
  h2.out { color: var(--danger); }
  ul { list-style: none; margin: 0 0 0.8rem; padding: 0; }
  li { display: flex; align-items: center; gap: 0.4rem; padding: 0.35rem 0; border-bottom: 1px solid var(--border); min-height: 2.5rem; }
  li input { flex: 1; padding: 0.3rem 0.5rem; }
  .name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .use { font-size: 0.8rem; }
  li button { font-size: 0.82rem; padding: 0.2rem 0.5rem; }
  .danger { color: var(--danger); }
  .sys { font-size: 0.75rem; color: var(--text-muted); border: 1px solid var(--border); border-radius: 999px; padding: 0.05rem 0.5rem; margin-right: 0.35rem; }
  .add { display: flex; gap: 0.5rem; }
  .hint { font-size: 0.82rem; margin-top: 0.75rem; }
</style>
