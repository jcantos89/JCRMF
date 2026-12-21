<script lang="ts">
  // Lançamento financeiro (receita/despesa). "Salvar e novo" mantém o painel aberto para digitação em sequência.
  import {
    api, errorMessage, type Account, type Category, type Direction, type Transaction, type TransactionInput,
  } from "../api";
  import { confirmDestructive } from "../confirm.svelte";
  import { formatCaseNumber } from "../documents";
  import { installmentLabel, PAYMENT_METHODS, settledStatus } from "../finance";
  import { formatBRL, todayISO } from "../format";
  import { toast } from "../toast.svelte";
  import { ui } from "../ui.svelte";
  import CasePicker from "./CasePicker.svelte";
  import ClientPicker from "./ClientPicker.svelte";
  import DateInput from "./DateInput.svelte";
  import MoneyInput from "./MoneyInput.svelte";
  import SlideOver from "./SlideOver.svelte";

  export interface TxPreset {
    direction?: Direction;
    case_id?: number | null;
    case_label?: string;
    client_id?: number | null;
    client_name?: string;
  }

  let {
    open = $bindable(false),
    tx = null,
    preset = null,
    onsaved,
  }: { open: boolean; tx?: Transaction | null; preset?: TxPreset | null; onsaved?: (t: Transaction) => void } = $props();

  const LAST_ACCOUNT = "lawcrm.finance.lastAccount";

  let direction = $state<Direction>("in");
  let amount = $state<number | null>(null);
  let date = $state("");
  let dateErr = $state("");
  let settled = $state(true);
  let settledTouched = false;
  let category = $state("");
  let accountId = $state<number | null>(null);
  let description = $state("");
  let paymentMethod = $state("");
  let nfse = $state("");
  let caseId = $state<number | null>(null);
  let caseLabel = $state("");
  let clientId = $state<number | null>(null);
  let clientName = $state("");
  let accounts = $state<Account[]>([]);
  let categories = $state<Category[]>([]);
  let saving = $state(false);
  let submitted = $state(false);
  let again = false;

  $effect(() => {
    if (!open) return;
    const t = tx;
    const p = preset;
    direction = t?.direction ?? p?.direction ?? "in";
    amount = t?.amount_cents ?? null;
    date = t?.date ?? todayISO();
    settled = t ? t.status !== "Previsto" : true;
    settledTouched = !!t;
    category = t?.category ?? "";
    description = t?.description ?? "";
    paymentMethod = t?.payment_method ?? "";
    nfse = t?.nfse_number ?? "";
    caseId = t?.case_id ?? p?.case_id ?? null;
    caseLabel = t ? (t.case_number ? formatCaseNumber(t.case_number) : t.case_id ? "Processo sem número" : "") : (p?.case_label ?? "");
    clientId = t?.client_id ?? p?.client_id ?? null;
    clientName = t?.client_name ?? p?.client_name ?? "";
    submitted = false;
    accountId = t?.account_id ?? null;
    Promise.all([api.finance.accounts(), api.finance.categories()])
      .then(([a, c]) => {
        accounts = a;
        categories = c;
        if (accountId == null) {
          const last = Number(localStorage.getItem(LAST_ACCOUNT));
          accountId = (a.find((x) => x.id === last) ?? a[0])?.id ?? null;
        }
        if (t && !a.some((x) => x.id === t.account_id)) {
          // conta arquivada: mantém visível para a edição
          accounts = [...a, { id: t.account_id, name: `${t.account_name} (arquivada)` } as Account];
        }
      })
      .catch((e) => toast(errorMessage(e), "error"));
  });

  const cats = $derived(categories.filter((c) => c.direction === direction));

  // Trocar receita/despesa: categoria precisa ser da mesma direção.
  $effect(() => {
    if (cats.length && !cats.some((c) => c.name === category)) category = "";
  });

  // Data futura sugere "previsto"; passada/hoje sugere realizado — até o usuário mexer no campo.
  $effect(() => {
    const d = date;
    if (!settledTouched && d) settled = d <= todayISO();
  });

  const amountErr = $derived(amount && amount > 0 ? "" : "Informe o valor.");
  const categoryErr = $derived(category ? "" : "Escolha a categoria.");
  const accountErr = $derived(accountId ? "" : "Escolha a conta.");
  const nfseErr = $derived(
    !nfse.trim() || /^[A-Za-z0-9 ./-]{1,30}$/.test(nfse.trim()) ? "" : "Use até 30 letras, números, ponto, barra ou hífen.",
  );
  const parcel = $derived(tx ? installmentLabel(tx) : null);

  function reset() {
    amount = null;
    description = "";
    submitted = false;
    document.getElementById("txf-amount")?.focus();
  }

  async function submit(e?: Event) {
    e?.preventDefault();
    const keepOpen = again;
    again = false;
    submitted = true;
    if (amountErr) return document.getElementById("txf-amount")?.focus();
    if (dateErr) return document.getElementById("txf-date")?.focus();
    if (categoryErr) return document.getElementById("txf-cat")?.focus();
    if (accountErr) return document.getElementById("txf-acc")?.focus();
    if (direction === "in" && nfseErr) return document.getElementById("txf-nfse")?.focus();
    const input: TransactionInput = {
      account_id: accountId!,
      direction,
      amount_cents: amount!,
      category,
      description: description.trim() || null,
      date,
      case_id: caseId,
      client_id: clientId,
      status: settled ? settledStatus(direction) : "Previsto",
      payment_method: paymentMethod || null,
      nfse_number: direction === "in" ? nfse.trim() || null : null,
    };
    saving = true;
    try {
      const saved = tx ? await api.finance.update(tx.id, input) : await api.finance.create(input);
      localStorage.setItem(LAST_ACCOUNT, String(input.account_id));
      toast(`${direction === "in" ? "Receita" : "Despesa"} de ${formatBRL(saved.amount_cents)} ${tx ? "atualizada" : "registrada"}.`);
      ui.dataChanged();
      onsaved?.(saved);
      if (keepOpen && !tx) reset();
      else open = false;
    } catch (err) {
      toast(errorMessage(err), "error");
    } finally {
      saving = false;
    }
  }

  async function remove() {
    if (!tx) return;
    if (!(await confirmDestructive("Excluir lançamento?", `${tx.category} de ${formatBRL(tx.amount_cents)} será excluído.`))) return;
    try {
      await api.finance.remove(tx.id);
      toast("Lançamento excluído.");
      open = false;
      ui.dataChanged();
    } catch (err) {
      toast(errorMessage(err), "error");
    }
  }
</script>

<SlideOver bind:open title={tx ? "Editar lançamento" : "Novo lançamento"} onsubmitshortcut={() => submit()}>
  <form id="tx-form" onsubmit={submit} novalidate>
    {#if parcel}
      <p class="contract-note">
        <strong>{parcel}</strong> de um contrato. Valor, data e conta podem ser ajustados só nesta parcela;
        a descrição do contrato e a exclusão ficam na aba Contratos.
      </p>
    {:else}
    <div class="seg dir" role="radiogroup" aria-label="Tipo de lançamento">
      <button type="button" role="radio" aria-checked={direction === "in"} class={["in", { on: direction === "in" }]}
        onclick={() => (direction = "in")}>Receita</button>
      <button type="button" role="radio" aria-checked={direction === "out"} class={["out", { on: direction === "out" }]}
        onclick={() => (direction = "out")}>Despesa</button>
    </div>
    {/if}

    <div class="row2">
      <label>
        <span>Valor <span class="req" aria-hidden="true">*</span></span>
        <MoneyInput id="txf-amount" data-autofocus bind:value={amount} aria-invalid={submitted && !!amountErr} />
        {#if submitted && amountErr}<span class="err">{amountErr}</span>{/if}
      </label>
      <label>
        <span>Data <span class="req" aria-hidden="true">*</span></span>
        <DateInput id="txf-date" bind:value={date} bind:error={dateErr} />
        {#if dateErr}<span class="err">{dateErr}</span>{/if}
      </label>
    </div>

    <label class="check">
      <input type="checkbox" bind:checked={settled} onchange={() => (settledTouched = true)} />
      <span>{direction === "in" ? "Já recebido" : "Já pago"}</span>
      <span class="hint">{settled ? "Entra no saldo da conta." : "Fica como previsto (a " + (direction === "in" ? "receber" : "pagar") + ")."}</span>
    </label>

    <div class="row2">
      <label>
        <span>Categoria <span class="req" aria-hidden="true">*</span></span>
        <select id="txf-cat" bind:value={category} aria-invalid={submitted && !!categoryErr}>
          <option value="" disabled>Escolha…</option>
          {#each cats as c (c.id)}<option value={c.name}>{c.name}</option>{/each}
        </select>
        {#if submitted && categoryErr}<span class="err">{categoryErr}</span>{/if}
      </label>
      <label>
        <span>Conta <span class="req" aria-hidden="true">*</span></span>
        <select id="txf-acc" bind:value={accountId} aria-invalid={submitted && !!accountErr}>
          {#each accounts as a (a.id)}<option value={a.id}>{a.name}</option>{/each}
        </select>
        {#if submitted && accountErr}<span class="err">{accountErr}</span>{/if}
      </label>
    </div>

    <label>
      Descrição
      <input bind:value={description} maxlength="500" autocomplete="off"
        placeholder={direction === "in" ? "Ex.: Honorários iniciais — parcela 1/3" : "Ex.: Guia de custas — apelação"} />
    </label>

    <label>
      Processo
      <CasePicker bind:value={caseId} selectedLabel={caseLabel}
        onpick={(it) => {
          caseLabel = it?.label ?? "";
          if (it?.clientId) { clientId = it.clientId; clientName = it.clientName ?? ""; }
        }} />
    </label>

    <label>
      Cliente
      {#if caseId}
        <input value={clientName} disabled title="Definido pelo processo" />
        <span class="hint">Definido pelo processo.</span>
      {:else}
        <ClientPicker bind:value={clientId} selectedName={clientName} clearable
          onpick={(it) => (clientName = it?.label ?? "")} />
      {/if}
    </label>

    <div class={direction === "in" ? "row2" : ""}>
      <label>
        Forma de pagamento
        <select bind:value={paymentMethod}>
          <option value="">—</option>
          {#each PAYMENT_METHODS as m (m)}<option value={m}>{m}</option>{/each}
        </select>
      </label>
      {#if direction === "in"}
        <label>
          Nº da NFS-e
          <input id="txf-nfse" bind:value={nfse} maxlength="30" autocomplete="off" placeholder="Opcional"
            aria-invalid={!!nfseErr} />
          {#if nfseErr}<span class="err">{nfseErr}</span>{:else}<span class="hint">Nota fiscal de serviço deste recebimento.</span>{/if}
        </label>
      {/if}
    </div>
  </form>

  {#snippet footer()}
    {#if tx && !tx.contract_id}<button type="button" class="ghost danger" onclick={remove}>Excluir</button>{/if}
    <span class="kbd-hint muted"><kbd>Ctrl+Enter</kbd> salva</span>
    {#if !tx}
      <button type="submit" form="tx-form" disabled={saving} onclick={() => (again = true)}>Salvar e novo</button>
    {:else}
      <button type="button" onclick={() => (open = false)}>Cancelar</button>
    {/if}
    <button type="submit" form="tx-form" class="primary" disabled={saving}>
      {saving ? "Salvando…" : tx ? "Salvar" : "Registrar"}
    </button>
  {/snippet}
</SlideOver>

<style>
  form { display: grid; gap: 1rem; }
  .req { color: var(--danger); }
  .row2 { display: grid; grid-template-columns: 1fr 1fr; gap: 0.75rem; align-items: start; }
  .seg { display: grid; grid-template-columns: 1fr 1fr; gap: 3px; border: 1px solid var(--border); border-radius: var(--radius); padding: 3px; }
  .seg button { border: none; justify-content: center; background: transparent; padding: 0.45rem; font-weight: 500; }
  .seg button.on { color: #fff; font-weight: 650; }
  .seg .in.on { background: var(--success, #15803d); }
  .seg .out.on { background: var(--danger); }
  .check { display: grid; grid-template-columns: auto 1fr; column-gap: 0.5rem; align-items: center; cursor: pointer; }
  .check input { width: auto; margin: 0; }
  .check .hint { grid-column: 2; }
  .danger { color: var(--danger); }
  .kbd-hint { margin-right: auto; font-size: 0.82rem; align-self: center; }
  input:disabled { opacity: 0.7; }
  .contract-note { margin: 0; padding: 0.6rem 0.75rem; border-radius: var(--radius); background: var(--surface-2); font-size: 0.88rem; }
</style>
