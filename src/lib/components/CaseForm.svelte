<script lang="ts">
  // Formulário de processo (criar/editar) no painel lateral.
  import { api, errorMessage, type Case, type CaseInput, type CaseKind, type Lawyer } from "../api";
  import { isValidCNJ, maskCNJ, onlyDigits } from "../documents";
  import { todayISO } from "../format";
  import { AREAS, CASE_KINDS, CASE_STATUSES, areaLabel, isClosedStatus } from "../legal";
  import { toast } from "../toast.svelte";
  import ClientPicker from "./ClientPicker.svelte";
  import DateInput from "./DateInput.svelte";
  import MoneyInput from "./MoneyInput.svelte";
  import SlideOver from "./SlideOver.svelte";

  let {
    open = $bindable(false),
    kase = null,
    presetClient = null,
    onsaved,
  }: {
    open: boolean;
    kase?: Case | null;
    presetClient?: { id: number; name: string } | null;
    onsaved?: (c: Case) => void;
  } = $props();

  type Fields = {
    client_id: number | null;
    client_name: string;
    kind: CaseKind;
    number: string;
    court: string;
    area: string;
    status: string;
    opposing_party: string;
    value_claim: number | null;
    opened_at: string;
    closed_at: string;
    lawyer_id: number | null;
    notes: string;
  };

  let f = $state<Fields>(blank());
  let lawyers = $state<Lawyer[]>([]);
  let submitted = $state(false);
  let saving = $state(false);
  let openedErr = $state("");
  let closedErr = $state("");

  function blank(): Fields {
    return {
      client_id: null, client_name: "", kind: "Judicial", number: "", court: "", area: "", status: "Ativo", opposing_party: "",
      value_claim: null, opened_at: todayISO(), closed_at: "", lawyer_id: null, notes: "",
    };
  }

  $effect(() => {
    if (!open) return;
    const k = kase;
    const p = presetClient;
    f = k
      ? {
          client_id: k.client_id, client_name: k.client_name, kind: k.kind,
          number: k.kind === "Judicial" ? maskCNJ(k.number ?? "") : (k.number ?? ""), court: k.court ?? "",
          area: k.area, status: k.status, opposing_party: k.opposing_party ?? "", value_claim: k.value_claim,
          opened_at: k.opened_at ?? "", closed_at: k.closed_at ?? "", lawyer_id: k.lawyer_id, notes: k.notes ?? "",
        }
      : { ...blank(), client_id: p?.id ?? null, client_name: p?.name ?? "" };
    submitted = false;
    // inclui o responsável atual mesmo se desativado, para não perdê-lo ao salvar
    const current = k?.lawyer_id ?? null;
    api.lawyers
      .list(true)
      .then((l) => (lawyers = l.filter((x) => x.active || x.id === current)))
      .catch(() => (lawyers = []));
  });

  const judicial = $derived(f.kind === "Judicial");
  const cnjDigits = $derived(onlyDigits(f.number));
  const cnjState = $derived(
    !judicial || cnjDigits.length === 0
      ? "empty"
      : cnjDigits.length < 20 ? "partial" : isValidCNJ(cnjDigits) ? "ok" : "bad",
  );

  function setKind(k: CaseKind) {
    if (f.kind === k) return;
    f.kind = k;
    // o número CNJ mascarado não serve como protocolo (e vice-versa)
    f.number = k === "Judicial" ? maskCNJ(f.number) : f.number;
  }

  const errors = $derived.by(() => {
    const e: Record<string, string> = {};
    if (!f.client_id) e.client = "Selecione um cliente da lista.";
    if (!f.area) e.area = "Escolha a área.";
    if (cnjState === "partial") e.number = "Número incompleto (20 dígitos).";
    if (cnjState === "bad") e.number = "Dígitos verificadores não conferem — confira o número.";
    if (openedErr) e.opened_at = openedErr;
    if (closedErr) e.closed_at = closedErr;
    if (f.opened_at && f.closed_at && f.closed_at < f.opened_at) e.closed_at = "Anterior à distribuição.";
    return e;
  });

  async function submit(ev?: Event) {
    ev?.preventDefault();
    submitted = true;
    const first = Object.keys(errors)[0];
    if (first) {
      document.getElementById(`csf-${first}`)?.focus();
      return;
    }
    const input: CaseInput = {
      client_id: f.client_id!,
      kind: f.kind,
      number: judicial ? cnjDigits || null : f.number.trim() || null,
      court: f.court.trim() || null,
      area: f.area,
      status: f.status,
      opposing_party: f.opposing_party.trim() || null,
      value_claim: f.value_claim,
      opened_at: f.opened_at || null,
      closed_at: isClosedStatus(f.status) ? f.closed_at || null : null,
      notes: f.notes.trim() || null,
      lawyer_id: f.lawyer_id,
    };
    saving = true;
    try {
      const saved = kase ? await api.cases.update(kase.id, input) : await api.cases.create(input);
      toast(kase ? "Processo atualizado." : "Processo cadastrado.");
      open = false;
      onsaved?.(saved);
    } catch (err) {
      toast(errorMessage(err), "error");
    } finally {
      saving = false;
    }
  }

  const show = (k: string) => (submitted || k === "number" ? errors[k] : "");
</script>

<SlideOver bind:open title={kase ? "Editar processo" : "Novo processo"} onsubmitshortcut={() => submit()}>
  <form id="case-form" onsubmit={submit} novalidate>
    <label>
      <span>Cliente <span class="req" aria-hidden="true">*</span></span>
      <ClientPicker id="csf-client" bind:value={f.client_id} selectedName={f.client_name} invalid={!!show("client")} />
      {#if show("client")}<span class="err">{show("client")}</span>{/if}
    </label>

    <div class="seg" role="radiogroup" aria-label="Natureza">
      {#each CASE_KINDS as k (k)}
        <button type="button" role="radio" aria-checked={f.kind === k} class={{ on: f.kind === k }}
          onclick={() => setKind(k)}>{k}</button>
      {/each}
    </div>

    {#if judicial}
      <label>
        Número CNJ
        <input id="csf-number" data-autofocus={presetClient || kase ? true : undefined} class="mono"
          value={f.number} oninput={(e) => (f.number = e.currentTarget.value = maskCNJ(e.currentTarget.value))}
          inputmode="numeric" placeholder="0000000-00.0000.0.00.0000" aria-invalid={cnjState === "bad"} />
        {#if cnjState === "bad"}<span class="err">{errors.number}</span>
        {:else if cnjState === "ok"}<span class="ok">✓ Número válido</span>
        {:else if show("number")}<span class="err">{show("number")}</span>
        {:else}<span class="hint">Opcional — deixe em branco se ainda não foi distribuído.</span>{/if}
      </label>
    {:else}
      <label>
        Número / protocolo
        <input id="csf-number" data-autofocus={presetClient || kase ? true : undefined} bind:value={f.number}
          maxlength="60" placeholder="Ex.: SEI 00000.000000/2026-00 · Livro 12, fls. 34" />
        <span class="hint">Procedimento em cartório, órgão administrativo, câmara arbitral… Opcional.</span>
      </label>
    {/if}

    <div class="row">
      <label>
        <span>Área <span class="req" aria-hidden="true">*</span></span>
        <select id="csf-area" bind:value={f.area} aria-invalid={!!show("area")}>
          <option value="" disabled>Selecione…</option>
          {#each AREAS as a (a)}<option value={a}>{areaLabel(a)}</option>{/each}
        </select>
        {#if show("area")}<span class="err">{show("area")}</span>{/if}
      </label>
      <label>
        Status
        <select bind:value={f.status}>
          {#each CASE_STATUSES as s (s)}<option value={s}>{s}</option>{/each}
        </select>
      </label>
    </div>

    <label>
      {judicial ? "Tribunal / vara" : "Órgão / cartório"}
      <input bind:value={f.court} maxlength="200"
        placeholder={judicial ? "Ex.: TJSP — 3ª Vara Cível do Foro Central" : "Ex.: 2º Tabelionato de Notas"} />
    </label>

    <label>
      Parte contrária
      <input bind:value={f.opposing_party} maxlength="200" />
    </label>

    <div class="row">
      <label>
        Valor da causa
        <MoneyInput bind:value={f.value_claim} />
      </label>
      <label>
        Advogado responsável
        <select bind:value={f.lawyer_id}>
          <option value={null}>—</option>
          {#each lawyers as l (l.id)}
            <option value={l.id}>{l.name}{l.oab ? ` — OAB ${l.oab}/${l.oab_uf ?? ""}` : ""}{l.active ? "" : " (desativado)"}</option>
          {/each}
        </select>
        {#if lawyers.length === 0}<span class="hint">Cadastre advogados em Configurações.</span>{/if}
      </label>
    </div>

    <div class="row">
      <label>
        {judicial ? "Distribuído em" : "Iniciado em"}
        <DateInput id="csf-opened_at" bind:value={f.opened_at} bind:error={openedErr} />
        {#if show("opened_at")}<span class="err">{show("opened_at")}</span>{/if}
      </label>
      {#if isClosedStatus(f.status)}
        <label>
          Encerrado em
          <DateInput id="csf-closed_at" bind:value={f.closed_at} bind:error={closedErr} />
          {#if show("closed_at")}<span class="err">{show("closed_at")}</span>
          {:else}<span class="hint">Em branco = hoje.</span>{/if}
        </label>
      {/if}
    </div>

    <label>
      Observações
      <textarea bind:value={f.notes} rows="3" maxlength="5000"></textarea>
    </label>
  </form>

  {#snippet footer()}
    <span class="kbd-hint muted"><kbd>Ctrl+Enter</kbd> salva</span>
    <button type="button" onclick={() => (open = false)}>Cancelar</button>
    <button type="submit" form="case-form" class="primary" disabled={saving}>
      {saving ? "Salvando…" : kase ? "Salvar alterações" : "Cadastrar processo"}
    </button>
  {/snippet}
</SlideOver>

<style>
  .seg { display: grid; grid-template-columns: 1fr 1fr; border: 1px solid var(--border); border-radius: var(--radius); padding: 3px; gap: 3px; }
  .seg button { border: none; justify-content: center; padding: 0.4rem; background: transparent; }
  .seg button.on { background: var(--accent); color: var(--accent-fg); font-weight: 600; }
  form { display: grid; gap: 1rem; }
  .row { display: grid; grid-template-columns: 1fr 1fr; gap: 0.75rem; align-items: start; }
  .req { color: var(--danger); }
  .mono { font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; letter-spacing: 0.02em; }
  .ok { color: var(--success); font-size: 0.82rem; font-weight: 500; }
  .kbd-hint { margin-right: auto; font-size: 0.82rem; align-self: center; }
  textarea { resize: vertical; }
</style>
