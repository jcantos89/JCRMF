<script lang="ts">
  // Advogados do escritório: cadastro completo (obrigatório) e cópia da qualificação.
  import { untrack } from "svelte";
  import { api, errorMessage, type Lawyer } from "../../lib/api";
  import Icon from "../../lib/components/Icon.svelte";
  import LawyerForm from "../../lib/components/LawyerForm.svelte";
  import { confirmDestructive } from "../../lib/confirm.svelte";
  import { maritalLabel } from "../../lib/legal";
  import { toast } from "../../lib/toast.svelte";
  import { ui } from "../../lib/ui.svelte";

  let lawyers = $state<Lawyer[]>([]);
  let formOpen = $state(false);
  let editing = $state<Lawyer | null>(null);
  let loaded = $state(false);

  async function load() {
    try {
      lawyers = await api.lawyers.list(true);
    } catch (e) {
      toast(errorMessage(e), "error");
    } finally {
      loaded = true;
    }
  }
  $effect(() => {
    void ui.dataVersion;
    untrack(load);
  });

  /** Sugere o endereço do escritório já usado por outro advogado. */
  const defaultAddress = $derived(lawyers.find((l) => l.active && l.office_address)?.office_address ?? "");
  /** Cadastros antigos (antes da versão 0.1.1) podem estar incompletos. */
  const incomplete = (l: Lawyer) => !(l.oab && l.oab_uf && l.sex && l.marital_status && l.office_address && l.email);

  function add() {
    editing = null;
    formOpen = true;
  }
  function edit(l: Lawyer) {
    editing = l;
    formOpen = true;
  }

  async function copy(l: Lawyer) {
    try {
      const q = await api.lawyers.copyQualification(l.id);
      if (q.missing.length) toast(`Qualificação copiada, mas faltam: ${q.missing.join(", ")}. Complete o cadastro.`, "info", 7000);
      else toast("Qualificação copiada. É só colar na peça (Ctrl+V).");
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }

  async function toggle(l: Lawyer) {
    if (l.active) {
      const ok = await confirmDestructive(
        `Desativar ${l.name}?`,
        `O advogado deixa de aparecer nas listas de escolha.${l.cases ? ` Os ${l.cases} processos em que é responsável continuam com ele.` : ""} Você pode reativá-lo depois.`,
        "Desativar",
      );
      if (!ok) return;
    }
    try {
      await api.lawyers.setActive(l.id, !l.active);
      toast(l.active ? "Advogado desativado." : "Advogado reativado.");
      await load();
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }

  async function remove(l: Lawyer) {
    const ok = await confirmDestructive(`Excluir ${l.name}?`, "O cadastro será excluído permanentemente.", "Excluir");
    if (!ok) return;
    try {
      await api.lawyers.remove(l.id);
      toast("Advogado excluído.");
      await load();
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }
</script>

<section class="card form" aria-labelledby="adv-title">
  <div class="head">
    <h2 id="adv-title">Advogados</h2>
    <button onclick={add}>+ Novo advogado</button>
  </div>
  <p class="muted intro">
    Os advogados cadastrados aqui aparecem como responsáveis nos processos e tarefas. A qualificação
    completa é copiada pronta para as peças.
  </p>

  {#if loaded && lawyers.length === 0}
    <div class="empty">
      <p>Nenhum advogado cadastrado ainda.</p>
      <button class="primary" onclick={add}>Cadastrar o primeiro advogado</button>
    </div>
  {:else}
    <ul>
      {#each lawyers as l (l.id)}
        <li class={{ off: !l.active }}>
          <div class="grow">
            <div class="name">
              {l.name}
              {#if !l.active}<span class="tag">desativado</span>{/if}
              {#if incomplete(l)}<span class="tag warn"><Icon name="alert" size={12} /> cadastro incompleto</span>{/if}
            </div>
            <div class="muted small">
              {[l.oab && l.oab_uf ? `OAB ${l.oab}/${l.oab_uf}` : null, maritalLabel(l.marital_status, l.sex) || null, l.email]
                .filter(Boolean).join(" · ")}
              {#if l.cases} · {l.cases} {l.cases === 1 ? "processo" : "processos"}{/if}
            </div>
          </div>
          <div class="btns">
            <button onclick={() => copy(l)} title="Copiar a qualificação completa">
              <Icon name="copy" size={14} /> Copiar qualificação
            </button>
            <button class="ghost" onclick={() => edit(l)}>Editar</button>
            <button class="ghost" onclick={() => toggle(l)}>{l.active ? "Desativar" : "Reativar"}</button>
            {#if !l.active && l.cases === 0}
              <button class="ghost danger-text" onclick={() => remove(l)}>Excluir</button>
            {/if}
          </div>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<LawyerForm bind:open={formOpen} lawyer={editing} {defaultAddress} onsaved={load} />

<style>
  .form { display: grid; gap: 1rem; max-width: 720px; margin-bottom: 1rem; }
  .head { display: flex; align-items: center; justify-content: space-between; gap: 1rem; }
  h2 { margin: 0; }
  .intro { margin: -0.4rem 0 0; }
  ul { list-style: none; margin: 0; padding: 0; }
  li { display: flex; gap: 1rem; align-items: center; padding: 0.7rem 0; border-top: 1px solid var(--border); }
  li.off .name { color: var(--text-muted); }
  .grow { flex: 1; min-width: 0; display: grid; gap: 0.15rem; }
  .name { font-weight: 600; display: flex; gap: 0.5rem; align-items: center; flex-wrap: wrap; }
  .small { font-size: 0.85rem; }
  .btns { display: flex; gap: 0.3rem; flex: none; }
  .btns button { white-space: nowrap; }
  .tag { font-size: 0.72rem; font-weight: 500; padding: 0.05rem 0.45rem; border-radius: 999px; background: var(--surface-2); color: var(--text-muted); display: inline-flex; gap: 0.25rem; align-items: center; }
  .tag.warn { background: color-mix(in srgb, var(--warning) 14%, transparent); color: var(--warning); }
  .empty { display: grid; justify-items: start; gap: 0.6rem; }
  .empty p { margin: 0; }
</style>
