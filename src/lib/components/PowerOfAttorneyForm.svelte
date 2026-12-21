<script lang="ts">
  // Ferramentas → Gerar procuração: outorgados, poderes marcados e poderes específicos.
  import { api, errorMessage, type Lawyer, type PowerOfAttorney, type PowersInfo } from "../api";
  import { toast } from "../toast.svelte";
  import SlideOver from "./SlideOver.svelte";

  let {
    open = $bindable(false),
    clientId,
    clientName,
    onsaved,
  }: { open: boolean; clientId: number; clientName: string; onsaved?: (p: PowerOfAttorney) => void } = $props();

  const DEFAULT_POWERS = ["foro", "extra", "substabelecer"];
  const GENERAL = ["foro", "extra"];

  let info = $state<PowersInfo | null>(null);
  let lawyers = $state<Lawyer[]>([]);
  let chosenLawyers = $state<number[]>([]);
  let powers = $state<string[]>([]);
  let special = $state("");
  let saving = $state(false);
  let submitted = $state(false);

  $effect(() => {
    if (!open) return;
    submitted = false;
    Promise.all([api.documents.powersInfo(clientId), api.lawyers.list()])
      .then(([i, l]) => {
        info = i;
        lawyers = l;
        const last = i.last;
        const active = new Set(l.map((x) => x.id));
        const fromLast = last?.lawyer_ids.filter((x) => active.has(x)) ?? [];
        chosenLawyers = fromLast.length ? fromLast : i.suggested_lawyer_ids.slice(0, 1).length
          ? i.suggested_lawyer_ids.slice(0, 1) : l.slice(0, 1).map((x) => x.id);
        powers = last ? [...last.powers] : [...DEFAULT_POWERS];
        special = last?.special ?? "";
      })
      .catch((e) => toast(errorMessage(e), "error"));
  });

  const general = $derived(info?.catalog.filter(([k]) => GENERAL.includes(k)) ?? []);
  const specials = $derived(info?.catalog.filter(([k]) => !GENERAL.includes(k)) ?? []);

  function toggle<T>(list: T[], v: T, on: boolean): T[] {
    return on ? (list.includes(v) ? list : [...list, v]) : list.filter((x) => x !== v);
  }

  const lawyerErr = $derived(chosenLawyers.length ? "" : "Escolha ao menos um advogado.");
  const powersErr = $derived(powers.length || special.trim() ? "" : "Marque ao menos um poder.");

  function allSpecials(on: boolean) {
    const keys = specials.map(([k]) => k);
    powers = on ? [...new Set([...powers, ...keys])] : powers.filter((p) => !keys.includes(p));
  }

  async function submit(e?: Event) {
    e?.preventDefault();
    submitted = true;
    if (lawyerErr || powersErr) return;
    saving = true;
    try {
      const r = await api.documents.powerOfAttorney(clientId, {
        lawyer_ids: chosenLawyers, powers, special: special.trim() || null,
      });
      if (r.document.missing.length) {
        toast(`Procuração copiada — cole com Ctrl+V. Faltam no cadastro: ${r.document.missing.join(", ")}.`, "info", 9000);
      } else {
        toast("Procuração copiada — é só colar no editor de texto (Ctrl+V).");
      }
      open = false;
      onsaved?.(r.saved);
    } catch (err) {
      toast(errorMessage(err), "error");
    } finally {
      saving = false;
    }
  }
</script>

<SlideOver bind:open title="Gerar procuração" onsubmitshortcut={() => submit()}>
  <form id="poa-form" onsubmit={submit} novalidate>
    <p class="muted intro">
      Outorgante: <strong>{clientName}</strong>. O texto usa a qualificação do cadastro, a cidade do endereço do
      cliente e a data de hoje, e vai para a área de transferência. Os poderes ficam marcados na ficha.
    </p>

    <fieldset>
      <legend>Advogados (outorgados)</legend>
      {#if !lawyers.length}
        <p class="err">Cadastre os advogados em Configurações.</p>
      {/if}
      {#each lawyers as l (l.id)}
        <label class="check">
          <input type="checkbox" checked={chosenLawyers.includes(l.id)}
            onchange={(e) => (chosenLawyers = toggle(chosenLawyers, l.id, e.currentTarget.checked))} />
          <span>{l.name}{#if l.oab}<span class="muted">&nbsp;— OAB {l.oab}/{l.oab_uf}</span>{/if}
            {#if info?.suggested_lawyer_ids.includes(l.id)}<span class="tag">responsável</span>{/if}</span>
        </label>
      {/each}
      {#if submitted && lawyerErr}<span class="err">{lawyerErr}</span>{/if}
    </fieldset>

    <fieldset>
      <legend>Cláusula geral</legend>
      {#each general as [k, label] (k)}
        <label class="check">
          <input type="checkbox" checked={powers.includes(k)} onchange={(e) => (powers = toggle(powers, k, e.currentTarget.checked))} />
          <span>{label}</span>
        </label>
      {/each}
    </fieldset>

    <fieldset>
      <legend class="row">
        <span>Poderes especiais <span class="muted small">(CPC art. 105)</span></span>
        <span class="links">
          <button type="button" class="link" onclick={() => allSpecials(true)}>todos</button> ·
          <button type="button" class="link" onclick={() => allSpecials(false)}>nenhum</button>
        </span>
      </legend>
      <div class="grid">
        {#each specials as [k, label] (k)}
          <label class="check">
            <input type="checkbox" checked={powers.includes(k)} onchange={(e) => (powers = toggle(powers, k, e.currentTarget.checked))} />
            <span>{label}</span>
          </label>
        {/each}
      </div>
    </fieldset>

    <label>
      Poderes específicos
      <textarea bind:value={special} rows="3" maxlength="1000"
        placeholder="Ex.: representar o outorgante perante o INSS no requerimento de aposentadoria; assinar a escritura de inventário extrajudicial"></textarea>
      <span class="hint muted">Representação perante um órgão ou para uma tarefa determinada. Entra ao final dos poderes.</span>
    </label>
    {#if submitted && powersErr}<span class="err">{powersErr}</span>{/if}
  </form>
  {#snippet footer()}
    <span class="kbd-hint muted"><kbd>Ctrl+Enter</kbd> gera</span>
    <button type="button" onclick={() => (open = false)}>Cancelar</button>
    <button type="submit" form="poa-form" class="primary" disabled={saving || !lawyers.length}>
      {saving ? "Gerando…" : "Gerar e copiar"}
    </button>
  {/snippet}
</SlideOver>

<style>
  form { display: grid; gap: 1.1rem; }
  .intro { margin: 0; font-size: 0.88rem; line-height: 1.5; }
  fieldset { border: none; padding: 0; margin: 0; display: grid; gap: 0.35rem; }
  legend { font-size: 0.9rem; font-weight: 600; margin-bottom: 0.35rem; width: 100%; }
  legend.row { display: flex; justify-content: space-between; align-items: baseline; }
  .small { font-weight: 400; font-size: 0.8rem; }
  .links { font-weight: 400; font-size: 0.82rem; color: var(--text-muted); }
  .link { border: none; background: none; padding: 0; color: var(--accent); cursor: pointer; font-size: inherit; }
  .link:hover { text-decoration: underline; background: none; }
  .grid { display: grid; grid-template-columns: 1fr 1fr; gap: 0.35rem 0.75rem; }
  .check { display: flex; align-items: flex-start; gap: 0.5rem; font-weight: 400; cursor: pointer; }
  .check input { width: auto; margin-top: 0.2rem; }
  .tag { margin-left: 0.35rem; font-size: 0.72rem; background: var(--surface-2); border-radius: 999px; padding: 0 0.4rem; color: var(--text-muted); }
  .hint { font-size: 0.8rem; }
  .err { color: var(--danger); font-size: 0.85rem; }
  textarea { resize: vertical; }
  .kbd-hint { margin-right: auto; font-size: 0.82rem; align-self: center; }
</style>
