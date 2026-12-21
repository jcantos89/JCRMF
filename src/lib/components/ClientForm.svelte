<script lang="ts">
  // Formulário de cliente usado dentro do SlideOver (criar e editar).
  import { api, errorMessage, type Client, type ClientInput, type PersonKind, type Sex } from "../api";
  import { MARITAL, NATIONALITIES } from "../legal";
  import {
    isValidCNPJ, isValidCPF, maskCEP, maskDoc, maskPhone, normalizeDoc, onlyDigits, UFS,
  } from "../documents";
  import { toast } from "../toast.svelte";
  import SlideOver from "./SlideOver.svelte";

  let {
    open = $bindable(false),
    client = null,
    onsaved,
  }: { open: boolean; client?: Client | null; onsaved?: (c: Client) => void } = $props();

  type Fields = {
    kind: PersonKind;
    name: string;
    doc: string;
    email: string;
    phone: string;
    cep: string;
    address: string;
    city: string;
    state: string;
    notes: string;
    sex: Sex | "";
    nationality: string;
    marital_status: string;
    profession: string;
    rg: string;
    rg_issuer: string;
  };

  const empty = (): Fields => ({
    kind: "PF", name: "", doc: "", email: "", phone: "", cep: "", address: "", city: "", state: "", notes: "",
    sex: "", nationality: "brasileiro", marital_status: "", profession: "", rg: "", rg_issuer: "",
  });

  let f = $state<Fields>(empty());
  let errors = $state<Partial<Record<keyof Fields, string>>>({});
  let touched = $state<Partial<Record<keyof Fields, boolean>>>({});
  let saving = $state(false);

  // Reinicia o formulário sempre que o painel abre.
  $effect(() => {
    if (!open) return;
    const c = client;
    f = c
      ? {
          kind: c.kind,
          name: c.name,
          doc: maskDoc(c.kind, c.cpf_cnpj ?? ""),
          email: c.email ?? "",
          phone: maskPhone(c.phone ?? ""),
          cep: maskCEP(c.cep ?? ""),
          address: c.address ?? "",
          city: c.city ?? "",
          state: c.state ?? "",
          notes: c.notes ?? "",
          sex: c.sex ?? "",
          nationality: c.nationality ?? (c.kind === "PF" ? "brasileiro" : ""),
          marital_status: c.marital_status ?? "",
          profession: c.profession ?? "",
          rg: c.rg ?? "",
          rg_issuer: c.rg_issuer ?? "",
        }
      : empty();
    errors = {};
    touched = {};
  });

  function validate(): typeof errors {
    const e: typeof errors = {};
    if (f.name.trim().length < 2) e.name = "Informe o nome.";
    const doc = normalizeDoc(f.doc);
    if (doc) {
      if (f.kind === "PF" && !isValidCPF(doc)) e.doc = "CPF inválido — confira os dígitos.";
      if (f.kind === "PJ" && !isValidCNPJ(doc)) e.doc = "CNPJ inválido — confira os dígitos.";
    }
    if (f.email.trim() && !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(f.email.trim())) e.email = "E-mail inválido.";
    const ph = onlyDigits(f.phone);
    if (ph && (ph.length < 10 || ph.length > 11)) e.phone = "Use DDD + número.";
    const cep = onlyDigits(f.cep);
    if (cep && cep.length !== 8) e.cep = "CEP deve ter 8 dígitos.";
    return e;
  }

  // Erros aparecem só depois que o campo foi visitado (ou no envio).
  let shown = $derived.by(() => {
    const all = validate();
    const out: typeof errors = {};
    for (const k of Object.keys(all) as (keyof Fields)[]) if (touched[k] || errors[k]) out[k] = all[k];
    return out;
  });

  const blur = (k: keyof Fields) => () => (touched[k] = true);

  function setKind(k: PersonKind) {
    if (f.kind === k) return;
    f.kind = k;
    f.doc = maskDoc(k, f.doc);
  }

  async function submit(e?: Event) {
    e?.preventDefault();
    errors = validate();
    if (Object.keys(errors).length) {
      document.querySelector<HTMLElement>(`#cf-${Object.keys(errors)[0]}`)?.focus();
      return;
    }
    const input: ClientInput = {
      kind: f.kind,
      name: f.name,
      cpf_cnpj: normalizeDoc(f.doc) || null,
      email: f.email.trim() || null,
      phone: onlyDigits(f.phone) || null,
      cep: onlyDigits(f.cep) || null,
      address: f.address.trim() || null,
      city: f.city.trim() || null,
      state: f.state || null,
      notes: f.notes.trim() || null,
      ...(f.kind === "PF"
        ? {
            sex: f.sex || null,
            nationality: f.nationality.trim() || null,
            marital_status: f.marital_status || null,
            profession: f.profession.trim() || null,
            rg: f.rg.trim() || null,
            rg_issuer: f.rg_issuer.trim().toUpperCase() || null,
          }
        : { sex: null, nationality: null, marital_status: null, profession: null, rg: null, rg_issuer: null }),
    };
    saving = true;
    try {
      const saved = client ? await api.clients.update(client.id, input) : await api.clients.create(input);
      toast(client ? "Cliente atualizado." : "Cliente cadastrado.");
      open = false;
      onsaved?.(saved);
    } catch (err) {
      toast(errorMessage(err), "error");
    } finally {
      saving = false;
    }
  }

</script>

<SlideOver bind:open title={client ? "Editar cliente" : "Novo cliente"} onsubmitshortcut={() => submit()}>
  <form id="client-form" onsubmit={submit} novalidate>
    <div class="seg" role="radiogroup" aria-label="Tipo de pessoa">
      <button type="button" role="radio" aria-checked={f.kind === "PF"} class={{ on: f.kind === "PF" }}
        onclick={() => setKind("PF")}>Pessoa Física</button>
      <button type="button" role="radio" aria-checked={f.kind === "PJ"} class={{ on: f.kind === "PJ" }}
        onclick={() => setKind("PJ")}>Pessoa Jurídica</button>
    </div>

    <label>
      <span>{f.kind === "PF" ? "Nome completo" : "Razão social"} <span class="req" aria-hidden="true">*</span></span>
      <input id="cf-name" data-autofocus bind:value={f.name} onblur={blur("name")} maxlength="200" required
        aria-invalid={!!shown.name} autocomplete="off" />
      {#if shown.name}<span class="err">{shown.name}</span>{/if}
    </label>

    <label>
      {f.kind === "PF" ? "CPF" : "CNPJ"}
      <input id="cf-doc" value={f.doc} oninput={(e) => (f.doc = e.currentTarget.value = maskDoc(f.kind, e.currentTarget.value))}
        onblur={blur("doc")} inputmode={f.kind === "PF" ? "numeric" : "text"} aria-invalid={!!shown.doc}
        placeholder={f.kind === "PF" ? "000.000.000-00" : "00.000.000/0000-00"} />
      {#if shown.doc}<span class="err">{shown.doc}</span>
      {:else if f.kind === "PJ"}<span class="hint">Aceita o novo CNPJ alfanumérico.</span>{/if}
    </label>

    {#if f.kind === "PF"}
      <fieldset>
        <legend>Qualificação</legend>
        <div class="row">
          <div class="field">
            <span id="cf-sex-l">Sexo</span>
            <div class="seg small" role="radiogroup" aria-labelledby="cf-sex-l">
              <button type="button" role="radio" aria-checked={f.sex === "M"} class={{ on: f.sex === "M" }}
                onclick={() => (f.sex = "M")}>Masculino</button>
              <button type="button" role="radio" aria-checked={f.sex === "F"} class={{ on: f.sex === "F" }}
                onclick={() => (f.sex = "F")}>Feminino</button>
            </div>
          </div>
          <label>
            Estado civil
            <select bind:value={f.marital_status}>
              <option value="">—</option>
              {#each MARITAL as [key, m, fem] (key)}
                <option value={key}>{f.sex === "F" ? fem : f.sex === "M" ? m : m === fem ? m : `${m}/${fem}`}</option>
              {/each}
            </select>
          </label>
        </div>
        <div class="row">
          <label>
            Nacionalidade
            <input bind:value={f.nationality} list="cf-nationalities" maxlength="40" autocomplete="off" />
            <datalist id="cf-nationalities">
              {#each NATIONALITIES as n (n)}<option value={n}></option>{/each}
            </datalist>
            <span class="hint">No masculino; o app ajusta para o feminino.</span>
          </label>
          <label>
            Profissão
            <input bind:value={f.profession} maxlength="80" placeholder={f.sex === "F" ? "Ex.: professora" : "Ex.: engenheiro"} />
            <span class="hint">Como deve sair na peça.</span>
          </label>
        </div>
        <div class="row rg">
          <label>
            RG
            <input bind:value={f.rg} maxlength="30" placeholder="00.000.000-0" />
          </label>
          <label>
            Órgão emissor
            <input value={f.rg_issuer} oninput={(e) => (f.rg_issuer = e.currentTarget.value = e.currentTarget.value.toUpperCase())}
              maxlength="20" placeholder="SSP/SP" />
          </label>
        </div>
      </fieldset>
    {/if}

    <div class="row">
      <label>
        E-mail
        <input id="cf-email" type="email" bind:value={f.email} onblur={blur("email")} aria-invalid={!!shown.email} />
        {#if shown.email}<span class="err">{shown.email}</span>{/if}
      </label>
      <label>
        Telefone
        <input id="cf-phone" value={f.phone} oninput={(e) => (f.phone = e.currentTarget.value = maskPhone(e.currentTarget.value))}
          onblur={blur("phone")} inputmode="tel" placeholder="(00) 00000-0000" aria-invalid={!!shown.phone} />
        {#if shown.phone}<span class="err">{shown.phone}</span>{/if}
      </label>
    </div>

    <fieldset>
      <legend>Endereço</legend>
      <div class="row cep">
        <label>
          CEP
          <input id="cf-cep" value={f.cep} oninput={(e) => (f.cep = e.currentTarget.value = maskCEP(e.currentTarget.value))}
            onblur={blur("cep")} inputmode="numeric" placeholder="00000-000" aria-invalid={!!shown.cep} />
          {#if shown.cep}<span class="err">{shown.cep}</span>{/if}
        </label>
        <label>
          Logradouro, número e complemento
          <input bind:value={f.address} maxlength="250" />
        </label>
      </div>
      <div class="row city">
        <label>
          Cidade
          <input bind:value={f.city} maxlength="100" />
        </label>
        <label>
          UF
          <select bind:value={f.state}>
            <option value="">—</option>
            {#each UFS as uf (uf)}<option value={uf}>{uf}</option>{/each}
          </select>
        </label>
      </div>
    </fieldset>

    <label>
      Observações internas
      <textarea bind:value={f.notes} rows="3" maxlength="2000"></textarea>
      <span class="hint">Só para o escritório — não entram na qualificação.</span>
    </label>
  </form>

  {#snippet footer()}
    <span class="kbd-hint muted"><kbd>Ctrl+Enter</kbd> salva</span>
    <button type="button" onclick={() => (open = false)}>Cancelar</button>
    <button type="submit" form="client-form" class="primary" disabled={saving}>
      {saving ? "Salvando…" : client ? "Salvar alterações" : "Cadastrar cliente"}
    </button>
  {/snippet}
</SlideOver>

<style>
  form { display: grid; gap: 1rem; }
  .seg { display: grid; grid-template-columns: 1fr 1fr; border: 1px solid var(--border); border-radius: var(--radius); padding: 3px; gap: 3px; }
  .seg button { border: none; justify-content: center; padding: 0.4rem; background: transparent; }
  .seg button.on { background: var(--accent); color: var(--accent-fg); font-weight: 600; }
  .row { display: grid; grid-template-columns: 1fr 1fr; gap: 0.75rem; align-items: start; }
  .row.cep { grid-template-columns: 9.5rem 1fr; }
  .row.city { grid-template-columns: 1fr 5.5rem; }
  .row.rg { grid-template-columns: 1fr 9rem; }
  .field { display: grid; gap: 0.3rem; font-size: 0.9rem; font-weight: 500; }
  .seg.small button { padding: 0.3rem; font-size: 0.88rem; }
  fieldset { border: none; padding: 0; margin: 0; display: grid; gap: 0.75rem; }
  legend { font-size: 0.8rem; text-transform: uppercase; letter-spacing: 0.04em; color: var(--text-muted); font-weight: 600; margin-bottom: 0.5rem; }
  .req { color: var(--danger); }
  .kbd-hint { margin-right: auto; font-size: 0.82rem; align-self: center; }
  textarea { resize: vertical; }
</style>
