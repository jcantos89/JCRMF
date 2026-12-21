<script lang="ts">
  // Cadastro de advogado (Configurações). Todos os campos são obrigatórios: entram na qualificação.
  import { api, errorMessage, type Lawyer, type LawyerInput } from "../api";
  import { UFS } from "../documents";
  import { MARITAL } from "../legal";
  import { toast } from "../toast.svelte";
  import SlideOver from "./SlideOver.svelte";

  let {
    open = $bindable(false),
    lawyer = null,
    defaultAddress = "",
    onsaved,
  }: { open: boolean; lawyer?: Lawyer | null; defaultAddress?: string; onsaved?: (l: Lawyer) => void } = $props();

  const blank = (): LawyerInput => ({
    name: "", oab: "", oab_uf: "", sex: "", marital_status: "", office_address: "", email: "",
  });

  let f = $state<LawyerInput>(blank());
  let submitted = $state(false);
  let saving = $state(false);

  $effect(() => {
    if (!open) return;
    const l = lawyer;
    f = l
      ? {
          name: l.name, oab: l.oab ?? "", oab_uf: l.oab_uf ?? "", sex: l.sex ?? "",
          marital_status: l.marital_status ?? "", office_address: l.office_address ?? "", email: l.email ?? "",
        }
      : { ...blank(), office_address: defaultAddress };
    submitted = false;
  });

  const errors = $derived.by(() => {
    const e: Partial<Record<keyof LawyerInput, string>> = {};
    const name = f.name.trim();
    if (!name) e.name = "Informe o nome completo.";
    else if (!name.includes(" ")) e.name = "Informe nome e sobrenome.";
    if (!f.oab.trim()) e.oab = "Informe o número da OAB.";
    if (!f.oab_uf) e.oab_uf = "Escolha a UF.";
    if (!f.sex) e.sex = "Escolha o sexo.";
    if (!f.marital_status) e.marital_status = "Escolha o estado civil.";
    if (!f.office_address.trim()) e.office_address = "Informe o endereço do escritório.";
    if (!f.email.trim()) e.email = "Informe o e-mail.";
    else if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(f.email.trim())) e.email = "E-mail inválido.";
    return e;
  });
  const show = (k: keyof LawyerInput) => (submitted ? errors[k] : "");

  async function submit(ev?: Event) {
    ev?.preventDefault();
    submitted = true;
    const first = Object.keys(errors)[0];
    if (first) {
      document.getElementById(`lf-${first}`)?.focus();
      return;
    }
    saving = true;
    try {
      const saved = lawyer ? await api.lawyers.update(lawyer.id, f) : await api.lawyers.create(f);
      toast(lawyer ? "Advogado atualizado." : "Advogado cadastrado.");
      open = false;
      onsaved?.(saved);
    } catch (err) {
      toast(errorMessage(err), "error");
    } finally {
      saving = false;
    }
  }
</script>

<SlideOver bind:open title={lawyer ? "Editar advogado" : "Novo advogado"} onsubmitshortcut={() => submit()}>
  <form id="lawyer-form" onsubmit={submit} novalidate>
    <p class="muted small">Todos os campos são obrigatórios: eles compõem a qualificação usada nas peças.</p>

    <label>
      <span>Nome completo <span class="req" aria-hidden="true">*</span></span>
      <input id="lf-name" data-autofocus bind:value={f.name} maxlength="150" autocomplete="off"
        aria-invalid={!!show("name")} placeholder="Sem Dr./Dra." />
      {#if show("name")}<span class="err">{show("name")}</span>{/if}
    </label>

    <div class="row oab">
      <label>
        <span>OAB n.º <span class="req" aria-hidden="true">*</span></span>
        <input id="lf-oab" bind:value={f.oab} maxlength="20" placeholder="123.456" aria-invalid={!!show("oab")} />
        {#if show("oab")}<span class="err">{show("oab")}</span>{/if}
      </label>
      <label>
        <span>UF <span class="req" aria-hidden="true">*</span></span>
        <select id="lf-oab_uf" bind:value={f.oab_uf} aria-invalid={!!show("oab_uf")}>
          <option value="" disabled>—</option>
          {#each UFS as uf (uf)}<option value={uf}>{uf}</option>{/each}
        </select>
        {#if show("oab_uf")}<span class="err">{show("oab_uf")}</span>{/if}
      </label>
    </div>

    <div class="row">
      <div class="field">
        <span id="lf-sex-l">Sexo <span class="req" aria-hidden="true">*</span></span>
        <div class="seg" role="radiogroup" aria-labelledby="lf-sex-l" id="lf-sex" tabindex="-1">
          <button type="button" role="radio" aria-checked={f.sex === "M"} class={{ on: f.sex === "M" }}
            onclick={() => (f.sex = "M")}>Masculino</button>
          <button type="button" role="radio" aria-checked={f.sex === "F"} class={{ on: f.sex === "F" }}
            onclick={() => (f.sex = "F")}>Feminino</button>
        </div>
        {#if show("sex")}<span class="err">{show("sex")}</span>
        {:else}<span class="hint">Para “brasileiro/brasileira”, “inscrito/inscrita”.</span>{/if}
      </div>
      <label>
        <span>Estado civil <span class="req" aria-hidden="true">*</span></span>
        <select id="lf-marital_status" bind:value={f.marital_status} aria-invalid={!!show("marital_status")}>
          <option value="" disabled>—</option>
          {#each MARITAL as [key, m, fem] (key)}
            <option value={key}>{f.sex === "F" ? fem : f.sex === "M" ? m : m === fem ? m : `${m}/${fem}`}</option>
          {/each}
        </select>
        {#if show("marital_status")}<span class="err">{show("marital_status")}</span>{/if}
      </label>
    </div>

    <label>
      <span>Endereço do escritório <span class="req" aria-hidden="true">*</span></span>
      <textarea id="lf-office_address" bind:value={f.office_address} rows="2" maxlength="300"
        placeholder="Rua, número, complemento, bairro, cidade/UF, CEP" aria-invalid={!!show("office_address")}></textarea>
      {#if show("office_address")}<span class="err">{show("office_address")}</span>{/if}
    </label>

    <label>
      <span>E-mail <span class="req" aria-hidden="true">*</span></span>
      <input id="lf-email" type="email" bind:value={f.email} maxlength="120" aria-invalid={!!show("email")} />
      {#if show("email")}<span class="err">{show("email")}</span>
      {:else}<span class="hint">Sai na qualificação como endereço para intimações.</span>{/if}
    </label>
  </form>

  {#snippet footer()}
    <span class="kbd-hint muted"><kbd>Ctrl+Enter</kbd> salva</span>
    <button type="button" onclick={() => (open = false)}>Cancelar</button>
    <button type="submit" form="lawyer-form" class="primary" disabled={saving}>
      {saving ? "Salvando…" : lawyer ? "Salvar alterações" : "Cadastrar advogado"}
    </button>
  {/snippet}
</SlideOver>

<style>
  form { display: grid; gap: 1rem; }
  .row { display: grid; grid-template-columns: 1fr 1fr; gap: 0.75rem; align-items: start; }
  .row.oab { grid-template-columns: 1fr 6rem; }
  .field { display: grid; gap: 0.3rem; font-size: 0.9rem; font-weight: 500; align-content: start; }
  .seg { display: grid; grid-template-columns: 1fr 1fr; border: 1px solid var(--border); border-radius: var(--radius); padding: 3px; gap: 3px; }
  .seg button { border: none; justify-content: center; padding: 0.3rem; background: transparent; font-size: 0.88rem; }
  .seg button.on { background: var(--accent); color: var(--accent-fg); font-weight: 600; }
  .row > label { align-content: start; }
  .req { color: var(--danger); }
  .kbd-hint { margin-right: auto; font-size: 0.82rem; align-self: center; }
  textarea { resize: vertical; }
  .small { font-size: 0.85rem; margin: 0; }
</style>
