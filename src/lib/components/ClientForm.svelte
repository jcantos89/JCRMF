<script lang="ts">
  // Formulário de cliente usado dentro do SlideOver (criar e editar).
  import { api, errorMessage, type Client, type ClientInput, type PersonKind, type Sex } from "../api";
  import { MARITAL, NATIONALITIES } from "../legal";
  import {
    isValidCNPJ, isValidCPF, maskCEP, maskDoc, maskPhone, normalizeDoc, onlyDigits, UFS,
  } from "../documents";
  import { municipios, sameCity } from "../municipios";
  import { toast } from "../toast.svelte";
  import DateInput from "./DateInput.svelte";
  import SlideOver from "./SlideOver.svelte";

  let {
    open = $bindable(false),
    client = null,
    presetName = "",
    onsaved,
  }: {
    open: boolean;
    client?: Client | null;
    /** Nome já preenchido ao cadastrar (ex.: parte de uma publicação). */
    presetName?: string;
    onsaved?: (c: Client) => void;
  } = $props();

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
    birth_date: string;
    rep_name: string;
    rep_role: string;
    rep_sex: Sex | "";
    rep_nationality: string;
    rep_marital_status: string;
    rep_profession: string;
    rep_cpf: string;
    rep_rg: string;
    rep_rg_issuer: string;
    rep_address: string;
  };

  const empty = (): Fields => ({
    kind: "PF", name: "", doc: "", email: "", phone: "", cep: "", address: "", city: "", state: "", notes: "",
    sex: "", nationality: "brasileiro", marital_status: "", profession: "", rg: "", rg_issuer: "", birth_date: "",
    rep_name: "", rep_role: "", rep_sex: "", rep_nationality: "brasileiro", rep_marital_status: "", rep_profession: "",
    rep_cpf: "", rep_rg: "", rep_rg_issuer: "", rep_address: "",
  });

  let f = $state<Fields>(empty());
  let errors = $state<Partial<Record<keyof Fields, string>>>({});
  let touched = $state<Partial<Record<keyof Fields, boolean>>>({});
  let saving = $state(false);
  let birthErr = $state("");

  // Municípios da UF escolhida (lista do IBGE embutida no app).
  let cities = $state<string[]>([]);
  $effect(() => {
    const uf = f.state;
    municipios(uf).then((list) => {
      if (f.state !== uf) return;
      cities = list;
      // grafia oficial quando o nome digitado antes bate sem acento ("sao paulo" → "São Paulo")
      const hit = list.find((c) => sameCity(c, f.city));
      if (hit && hit !== f.city) f.city = hit;
    }).catch(() => (cities = []));
  });
  let cityKnown = $derived(!f.city || cities.includes(f.city));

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
          birth_date: c.birth_date ?? "",
          rep_name: c.rep_name ?? "",
          rep_role: c.rep_role ?? "",
          rep_sex: c.rep_sex ?? "",
          rep_nationality: c.rep_nationality ?? (c.kind === "PJ" ? "brasileiro" : ""),
          rep_marital_status: c.rep_marital_status ?? "",
          rep_profession: c.rep_profession ?? "",
          rep_cpf: maskDoc("PF", c.rep_cpf ?? ""),
          rep_rg: c.rep_rg ?? "",
          rep_rg_issuer: c.rep_rg_issuer ?? "",
          rep_address: c.rep_address ?? "",
        }
      : { ...empty(), name: presetName };
    birthErr = "";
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
    if (f.kind === "PF" && birthErr) e.birth_date = birthErr;
    if (f.kind === "PF" && f.birth_date && f.birth_date > new Date().toISOString().slice(0, 10)) {
      e.birth_date = "Data no futuro.";
    }
    const rc = normalizeDoc(f.rep_cpf);
    if (f.kind === "PJ" && rc && !isValidCPF(rc)) e.rep_cpf = "CPF inválido — confira os dígitos.";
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
            birth_date: f.birth_date || null,
          }
        : { sex: null, nationality: null, marital_status: null, profession: null, rg: null, rg_issuer: null, birth_date: null }),
      ...(f.kind === "PJ" && f.rep_name.trim()
        ? {
            rep_name: f.rep_name.trim(),
            rep_role: f.rep_role.trim() || null,
            rep_sex: f.rep_sex || null,
            rep_nationality: f.rep_nationality.trim() || null,
            rep_marital_status: f.rep_marital_status || null,
            rep_profession: f.rep_profession.trim() || null,
            rep_cpf: normalizeDoc(f.rep_cpf) || null,
            rep_rg: f.rep_rg.trim() || null,
            rep_rg_issuer: f.rep_rg_issuer.trim().toUpperCase() || null,
            rep_address: f.rep_address.trim() || null,
          }
        : {
            rep_name: null, rep_role: null, rep_sex: null, rep_nationality: null, rep_marital_status: null,
            rep_profession: null, rep_cpf: null, rep_rg: null, rep_rg_issuer: null, rep_address: null,
          }),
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

    <div class={f.kind === "PF" ? "row" : ""}>
    <label>
      {f.kind === "PF" ? "CPF" : "CNPJ"}
      <input id="cf-doc" value={f.doc} oninput={(e) => (f.doc = e.currentTarget.value = maskDoc(f.kind, e.currentTarget.value))}
        onblur={blur("doc")} inputmode={f.kind === "PF" ? "numeric" : "text"} aria-invalid={!!shown.doc}
        placeholder={f.kind === "PF" ? "000.000.000-00" : "00.000.000/0000-00"} />
      {#if shown.doc}<span class="err">{shown.doc}</span>
      {:else if f.kind === "PJ"}<span class="hint">Aceita o novo CNPJ alfanumérico.</span>{/if}
    </label>
    {#if f.kind === "PF"}
      <label>
        Data de nascimento
        <DateInput id="cf-birth_date" bind:value={f.birth_date} bind:error={birthErr} aria-invalid={!!shown.birth_date || !!birthErr} />
        {#if birthErr || shown.birth_date}<span class="err">{birthErr || shown.birth_date}</span>
        {:else}<span class="hint">Para o aviso de aniversário.</span>{/if}
      </label>
    {/if}
    </div>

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
    {:else}
      <fieldset>
        <legend>Administrador — quem assina pela empresa</legend>
        <div class="row">
          <label>
            Nome completo
            <input bind:value={f.rep_name} maxlength="200" autocomplete="off" />
          </label>
          <label>
            Cargo
            <input bind:value={f.rep_role} maxlength="60" list="cf-roles"
              placeholder={f.rep_sex === "F" ? "administradora" : "administrador"} />
            <datalist id="cf-roles">
              {#each ["sócio-administrador", "sócia-administradora", "administrador", "administradora", "diretor", "diretora", "presidente", "procurador", "procuradora"] as r (r)}
                <option value={r}></option>
              {/each}
            </datalist>
          </label>
        </div>
        <div class="row">
          <div class="field">
            <span id="cf-rsex-l">Sexo</span>
            <div class="seg small" role="radiogroup" aria-labelledby="cf-rsex-l">
              <button type="button" role="radio" aria-checked={f.rep_sex === "M"} class={{ on: f.rep_sex === "M" }}
                onclick={() => (f.rep_sex = "M")}>Masculino</button>
              <button type="button" role="radio" aria-checked={f.rep_sex === "F"} class={{ on: f.rep_sex === "F" }}
                onclick={() => (f.rep_sex = "F")}>Feminino</button>
            </div>
          </div>
          <label>
            Estado civil
            <select bind:value={f.rep_marital_status}>
              <option value="">—</option>
              {#each MARITAL as [key, m, fem] (key)}
                <option value={key}>{f.rep_sex === "F" ? fem : f.rep_sex === "M" ? m : m === fem ? m : `${m}/${fem}`}</option>
              {/each}
            </select>
          </label>
        </div>
        <div class="row">
          <label>
            Nacionalidade
            <input bind:value={f.rep_nationality} list="cf-nationalities-r" maxlength="40" autocomplete="off" />
            <datalist id="cf-nationalities-r">
              {#each NATIONALITIES as n (n)}<option value={n}></option>{/each}
            </datalist>
          </label>
          <label>
            Profissão
            <input bind:value={f.rep_profession} maxlength="80" placeholder="Ex.: empresário" />
          </label>
        </div>
        <div class="row three">
          <label>
            CPF
            <input id="cf-rep_cpf" value={f.rep_cpf} oninput={(e) => (f.rep_cpf = e.currentTarget.value = maskDoc("PF", e.currentTarget.value))}
              onblur={blur("rep_cpf")} inputmode="numeric" placeholder="000.000.000-00" aria-invalid={!!shown.rep_cpf} />
            {#if shown.rep_cpf}<span class="err">{shown.rep_cpf}</span>{/if}
          </label>
          <label>
            RG
            <input bind:value={f.rep_rg} maxlength="30" />
          </label>
          <label>
            Órgão
            <input value={f.rep_rg_issuer} oninput={(e) => (f.rep_rg_issuer = e.currentTarget.value = e.currentTarget.value.toUpperCase())}
              maxlength="20" placeholder="SSP/SP" />
          </label>
        </div>
        <label>
          Endereço residencial completo
          <input bind:value={f.rep_address} maxlength="300" placeholder="Rua, número, bairro, cidade/UF, CEP" />
          <span class="hint">Entra na qualificação da empresa, na procuração e na declaração.</span>
        </label>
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
          UF
          <select bind:value={f.state} onchange={() => (f.city = "")}>
            <option value="">—</option>
            {#each UFS as uf (uf)}<option value={uf}>{uf}</option>{/each}
          </select>
        </label>
        <label>
          Cidade
          {#if f.state && cities.length}
            <select bind:value={f.city}>
              <option value="">— escolha o município —</option>
              {#if !cityKnown}<option value={f.city}>{f.city} (como cadastrado)</option>{/if}
              {#each cities as c (c)}<option value={c}>{c}</option>{/each}
            </select>
          {:else}
            <input bind:value={f.city} maxlength="100" placeholder={f.state ? "" : "Escolha a UF para ver a lista"} />
          {/if}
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
  .row.city { grid-template-columns: 5.5rem 1fr; }
  .row.three { grid-template-columns: 1.2fr 1fr 6.5rem; }
  .row.rg { grid-template-columns: 1fr 9rem; }
  .field { display: grid; gap: 0.3rem; font-size: 0.9rem; font-weight: 500; }
  .seg.small button { padding: 0.3rem; font-size: 0.88rem; }
  fieldset { border: none; padding: 0; margin: 0; display: grid; gap: 0.75rem; }
  legend { font-size: 0.8rem; text-transform: uppercase; letter-spacing: 0.04em; color: var(--text-muted); font-weight: 600; margin-bottom: 0.5rem; }
  .req { color: var(--danger); }
  .kbd-hint { margin-right: auto; font-size: 0.82rem; align-self: center; }
  textarea { resize: vertical; }
</style>
