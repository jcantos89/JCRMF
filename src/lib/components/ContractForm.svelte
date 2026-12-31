<script lang="ts">
  // Contrato de honorários. Novo: valor total, à vista ou parcelado, vencimento de cada parcela.
  // Existente: resumo, parcelas (baixa manual) e edição de descrição, processo e observações.
  import { untrack } from "svelte";
  import {
    api, errorMessage, type Account, type Category, type ContractDetail, type ContractInput, type ContractTerms, type Lawyer,
    type PaymentKind, type Transaction,
  } from "../api";
  import { confirmDestructive } from "../confirm.svelte";
  import { formatCaseNumber } from "../documents";
  import {
    addMonths, contractPrice, IBS_CBS_BP, INSS_BP, INSTALLMENT_INTEREST_BP, isOverdue, isSettled, monthlyDueDates,
    PAYMENT_METHODS, splitInstallments,
  } from "../finance";
  import { formatBRL, formatDate, todayISO } from "../format";
  import { toast } from "../toast.svelte";
  import { ui } from "../ui.svelte";
  import Badge from "./Badge.svelte";
  import CasePicker from "./CasePicker.svelte";
  import ClientPicker from "./ClientPicker.svelte";
  import DateInput from "./DateInput.svelte";
  import Icon from "./Icon.svelte";
  import MoneyInput from "./MoneyInput.svelte";
  import SlideOver from "./SlideOver.svelte";

  export interface ContractPreset {
    client_id?: number | null;
    client_name?: string;
    case_id?: number | null;
    case_label?: string;
  }

  let {
    open = $bindable(false),
    contractId = null,
    preset = null,
    oneditparcel,
  }: {
    open: boolean;
    /** null = novo contrato. */
    contractId?: number | null;
    preset?: ContractPreset | null;
    /** Abre a parcela no formulário de lançamento. */
    oneditparcel?: (t: Transaction) => void;
  } = $props();

  const LAST_ACCOUNT = "lawcrm.finance.lastAccount";
  const MAX = 120;
  const today = todayISO();

  let detail = $state<ContractDetail | null>(null);
  let clientId = $state<number | null>(null);
  let clientName = $state("");
  let caseId = $state<number | null>(null);
  let caseLabel = $state("");
  let description = $state("");
  let total = $state<number | null>(null);
  let signedAt = $state("");
  let signedErr = $state("");
  let kind = $state<PaymentKind>("avista");
  let count = $state<number | null>(2);
  let dues = $state<string[]>([]);
  let dueErrs = $state<string[]>([]);
  let firstPaid = $state(true);
  let firstPaidTouched = false;
  let accountId = $state<number | null>(null);
  let category = $state("Honorários");
  let paymentMethod = $state("");
  let notes = $state("");
  let accounts = $state<Account[]>([]);
  let categories = $state<Category[]>([]);
  let saving = $state(false);
  let submitted = $state(false);
  // Tributos somados aos honorários e juros do parcelamento
  let withIbs = $state(true);
  let withInss = $state(true);
  let withInterest = $state(false);
  // Cláusulas do texto do contrato
  let object = $state("");
  let lawyerId = $state<number | null>(null);
  let forum = $state("");
  let finePct = $state<number | null>(10);
  let lateInterestPct = $state<number | null>(1);
  let lateIndex = $state("IPCA");
  let lawyers = $state<Lawyer[]>([]);
  let generateText = $state(true);
  let generating = $state(false);

  const isNew = $derived(contractId == null);
  const n = $derived(kind === "avista" ? 1 : Math.trunc(count ?? 0));

  function fill(d: ContractDetail | null) {
    detail = d;
    clientId = d?.client_id ?? preset?.client_id ?? null;
    clientName = d?.client_name ?? preset?.client_name ?? "";
    caseId = d?.case_id ?? preset?.case_id ?? null;
    caseLabel = d ? (d.case_number ? formatCaseNumber(d.case_number) : d.case_id ? "Processo sem número" : "") : (preset?.case_label ?? "");
    description = d?.description ?? "";
    notes = d?.notes ?? "";
    object = d?.object ?? "";
    lawyerId = d?.lawyer_id ?? null;
    forum = d?.forum ?? "";
    finePct = (d?.late_fine_bp ?? 1000) / 100;
    lateInterestPct = (d?.late_interest_bp ?? 100) / 100;
    lateIndex = d?.late_index ?? "IPCA";
  }

  const pctErr = (v: number | null, max: number) => (v == null || !(v >= 0) || v > max ? `De 0 a ${max}%.` : "");
  const fineErr = $derived(pctErr(finePct, 20));
  const lateErr = $derived(pctErr(lateInterestPct, 10));
  function terms(): ContractTerms {
    return {
      object: object.trim() || null,
      lawyer_id: lawyerId,
      forum: forum.trim() || null,
      late_fine_bp: Math.round((finePct ?? 0) * 100),
      late_interest_bp: Math.round((lateInterestPct ?? 0) * 100),
      late_index: lateIndex,
    };
  }

  /** Gera o contrato completo e copia (avisa o que faltou no cadastro). */
  async function generate(id: number) {
    generating = true;
    try {
      const doc = await api.documents.contract(id);
      toast(
        doc.missing.length
          ? `Contrato copiado — cole no editor de texto. Faltou no cadastro: ${doc.missing.join(", ")}.`
          : "Contrato completo copiado — cole no editor de texto.",
        doc.missing.length ? "info" : "success",
        doc.missing.length ? 12000 : 5000,
      );
    } catch (err) {
      toast(errorMessage(err), "error");
    } finally {
      generating = false;
    }
  }

  async function saveAndGenerate() {
    if (!detail) return;
    if (fineErr || lateErr) return;
    try {
      fill(await api.contracts.update(detail.id, {
        description: description.trim(), case_id: caseId, notes: notes.trim() || null, terms: terms(),
      }));
      await generate(detail.id);
    } catch (err) {
      toast(errorMessage(err), "error");
    }
  }

  async function reload() {
    if (contractId == null) return;
    try {
      fill(await api.contracts.get(contractId));
    } catch (e) {
      toast(errorMessage(e), "error");
      open = false;
    }
  }

  $effect(() => {
    if (!open) return;
    const id = contractId;
    untrack(() => {
      api.lawyers.list().then((l) => (lawyers = l)).catch(() => (lawyers = []));
      submitted = false;
      fill(null);
      if (id != null) {
        reload();
        return;
      }
      total = null;
      signedAt = today;
      kind = "avista";
      count = 2;
      dues = [today];
      dueErrs = [""];
      firstPaid = true;
      firstPaidTouched = false;
      withIbs = true;
      withInss = true;
      withInterest = false;
      generateText = true;
      category = "Honorários";
      paymentMethod = "";
      Promise.all([api.finance.accounts(), api.finance.categories()])
        .then(([a, c]) => {
          accounts = a;
          categories = c.filter((x) => x.direction === "in");
          const last = Number(localStorage.getItem(LAST_ACCOUNT));
          accountId = (a.find((x) => x.id === last) ?? a[0])?.id ?? null;
          if (!categories.some((x) => x.name === category)) category = categories[0]?.name ?? "";
        })
        .catch((e) => toast(errorMessage(e), "error"));
    });
  });

  // Ajusta a lista de vencimentos ao número de parcelas: novas parcelas seguem mês a mês.
  $effect(() => {
    const want = n;
    untrack(() => {
      if (!isNew || want < 1 || want > MAX) return;
      if (dues.length > want) {
        dues = dues.slice(0, want);
        dueErrs = dueErrs.slice(0, want);
      } else {
        const base = dues[0] || signedAt || today;
        while (dues.length < want) {
          const prev = dues[dues.length - 1];
          dues.push(prev ? addMonths(prev, 1) : addMonths(base, dues.length));
          dueErrs.push("");
        }
      }
    });
  });

  // 1º vencimento no futuro sugere "não pago"; hoje ou passado sugere pago — até o usuário mexer.
  $effect(() => {
    const d = dues[0];
    if (!firstPaidTouched && d) firstPaid = d <= today;
  });

  function repeatMonthly() {
    if (!dues[0]) return;
    dues = monthlyDueDates(dues[0], n);
    dueErrs = dues.map(() => "");
  }

  const price = $derived(
    contractPrice(total ?? 0, withIbs, withInss, n, kind === "parcelado" && withInterest ? INSTALLMENT_INTEREST_BP : 0),
  );
  const amounts = $derived(splitInstallments(price.total, n));
  const clientErr = $derived(clientId ? "" : "Escolha o cliente.");
  const descErr = $derived(description.trim() ? "" : "Descreva o contrato.");
  const totalErr = $derived(total && total > 0 ? (price.total < n ? "Valor pequeno demais para tantas parcelas." : "") : "Informe o valor dos honorários.");
  const countErr = $derived(kind === "parcelado" && (!Number.isInteger(count) || n < 2 || n > MAX) ? `Informe de 2 a ${MAX} parcelas.` : "");
  const duesErr = $derived(
    dues.slice(0, n).findIndex((d, i) => !d || dueErrs[i]) >= 0
      ? n === 1 ? "Informe a data do pagamento." : "Informe o vencimento de cada parcela."
      : "",
  );
  const accountErr = $derived(accountId ? "" : "Escolha a conta.");
  const categoryErr = $derived(category ? "" : "Escolha a categoria.");

  async function submit(e?: Event) {
    e?.preventDefault();
    submitted = true;
    if (!isNew) return saveEdit();
    const firstBad = [
      [clientErr, "ctf-client"], [descErr, "ctf-desc"], [totalErr, "ctf-total"], [signedErr, "ctf-signed"],
      [countErr, "ctf-count"], [duesErr, `ctf-due-${Math.max(0, dues.findIndex((d, i) => !d || dueErrs[i]))}`],
      [categoryErr, "ctf-cat"], [accountErr, "ctf-acc"], [fineErr, "ctf-fine"], [lateErr, "ctf-late"],
    ].find(([err]) => err);
    if (firstBad) return document.getElementById(firstBad[1])?.focus();
    const input: ContractInput = {
      client_id: clientId!,
      case_id: caseId,
      description: description.trim(),
      total_cents: price.total,
      fee_cents: total!,
      ibs_cbs: withIbs,
      inss: withInss,
      with_interest: kind === "parcelado" && withInterest,
      terms: terms(),
      payment_kind: kind,
      installments: n,
      signed_at: signedAt,
      due_dates: dues.slice(0, n),
      first_paid: firstPaid,
      account_id: accountId!,
      category,
      payment_method: paymentMethod || null,
      notes: notes.trim() || null,
    };
    saving = true;
    try {
      const d = await api.contracts.create(input);
      localStorage.setItem(LAST_ACCOUNT, String(input.account_id));
      const future = d.parcels.filter((p) => !isSettled(p.status)).length;
      toast(
        kind === "avista"
          ? `Contrato de ${formatBRL(d.total_cents)} registrado${future ? " como a receber" : " e recebido"}.`
          : `Contrato de ${formatBRL(d.total_cents)} em ${n} parcelas registrado. ${future} a receber.`,
      );
      ui.dataChanged();
      open = false;
      if (generateText) await generate(d.id);
    } catch (err) {
      toast(errorMessage(err), "error");
    } finally {
      saving = false;
    }
  }

  async function saveEdit() {
    if (!detail) return;
    if (descErr) return document.getElementById("ctf-desc")?.focus();
    if (fineErr || lateErr) return document.getElementById(fineErr ? "ctf-fine" : "ctf-late")?.focus();
    saving = true;
    try {
      fill(await api.contracts.update(detail.id, {
        description: description.trim(), case_id: caseId, notes: notes.trim() || null, terms: terms(),
      }));
      toast("Contrato atualizado.");
      ui.dataChanged();
      open = false;
    } catch (err) {
      toast(errorMessage(err), "error");
    } finally {
      saving = false;
    }
  }

  async function toggle(p: Transaction) {
    const settle = !isSettled(p.status);
    try {
      await api.finance.setSettled(p.id, settle);
      toast(settle ? `Parcela de ${formatBRL(p.amount_cents)} marcada como recebida.` : "Parcela voltou para a receber.");
      ui.dataChanged();
      await reload();
    } catch (err) {
      toast(errorMessage(err), "error");
    }
  }

  async function remove() {
    if (!detail) return;
    if (!(await confirmDestructive("Excluir contrato?",
      `O contrato e as ${detail.parcel_count} parcela(s) a receber serão excluídos.`))) return;
    try {
      await api.contracts.remove(detail.id);
      toast("Contrato excluído.");
      open = false;
      ui.dataChanged();
    } catch (err) {
      toast(errorMessage(err), "error");
    }
  }

  const kindLabel = (d: ContractDetail) => (d.payment_kind === "avista" ? "À vista" : `Parcelado em ${d.installments}×`);
</script>

<SlideOver bind:open title={isNew ? "Novo contrato" : "Contrato"} onsubmitshortcut={() => submit()}>
  <form id="contract-form" onsubmit={submit} novalidate>
    {#if detail}
      <div class="summary">
        <div class="who">
          <strong>{detail.client_name}</strong>
          <span class="muted">{kindLabel(detail)} · assinado em {formatDate(detail.signed_at)}</span>
        </div>
        <dl>
          <div><dt>Total</dt><dd>{formatBRL(detail.total_cents)}</dd></div>
          {#if detail.total_cents !== detail.fee_cents}<div><dt>Honorários</dt><dd>{formatBRL(detail.fee_cents)}</dd></div>{/if}
          {#if detail.ibs_cbs_cents}<div><dt>IBS/CBS</dt><dd>{formatBRL(detail.ibs_cbs_cents)}</dd></div>{/if}
          {#if detail.inss_cents}<div><dt>Contrib. prev.</dt><dd>{formatBRL(detail.inss_cents)}</dd></div>{/if}
          {#if detail.interest_cents}<div><dt>Juros (1% a.m.)</dt><dd>{formatBRL(detail.interest_cents)}</dd></div>{/if}
          <div><dt>Recebido</dt><dd class="pos">{formatBRL(detail.received_cents)}</dd></div>
          <div><dt>A receber</dt><dd>{formatBRL(detail.pending_cents)}</dd></div>
          {#if detail.overdue_cents}<div><dt>Em atraso</dt><dd class="neg">{formatBRL(detail.overdue_cents)}</dd></div>{/if}
        </dl>
        {#if detail.scheduled_cents !== detail.total_cents}
          <p class="warn">As parcelas somam {formatBRL(detail.scheduled_cents)} (alguma foi ajustada ou excluída).</p>
        {/if}
      </div>

      <section aria-labelledby="ctf-parcels">
        <h3 id="ctf-parcels">Parcelas</h3>
        <ul class="parcels">
          {#each detail.parcels as p (p.id)}
            <li class={{ late: isOverdue(p, today) }}>
              <span class="no">{p.installment_no ?? "—"}</span>
              <span class="date">{formatDate(p.date)}</span>
              <span class="amt">{formatBRL(p.amount_cents)}</span>
              <span class="st">
                {#if isOverdue(p, today)}<Badge label="Em atraso" tone="red" />{:else}<Badge label={p.status} />{/if}
                {#if p.nfse_number}<span class="muted nf">NFS-e {p.nfse_number}</span>{/if}
              </span>
              <span class="acts">
                <button type="button" class="ghost small" onclick={() => toggle(p)}>
                  {#if isSettled(p.status)}Reabrir{:else}<Icon name="check" size={14} />Receber{/if}
                </button>
                {#if oneditparcel}
                  <button type="button" class="ghost small" onclick={() => oneditparcel(p)}
                    aria-label={`Editar parcela ${p.installment_no ?? ""}`}>Editar</button>
                {/if}
              </span>
            </li>
          {/each}
        </ul>
        <p class="hint">A baixa é manual. Na véspera de cada vencimento em aberto o LawCRM avisa para cobrar o cliente.</p>
      </section>
    {:else}
      <label>
        <span>Cliente <span class="req" aria-hidden="true">*</span></span>
        <ClientPicker id="ctf-client" bind:value={clientId} selectedName={clientName} invalid={submitted && !!clientErr}
          onpick={(it) => {
            clientName = it?.label ?? "";
            caseId = null;
            caseLabel = "";
          }} />
        {#if submitted && clientErr}<span class="err">{clientErr}</span>{/if}
      </label>
    {/if}

    <label>
      <span>Descrição <span class="req" aria-hidden="true">*</span></span>
      <input id="ctf-desc" bind:value={description} maxlength="200" autocomplete="off" data-autofocus={!isNew || undefined}
        placeholder="Ex.: Honorários contratuais — ação revisional" aria-invalid={submitted && !!descErr} />
      {#if submitted && descErr}<span class="err">{descErr}</span>{/if}
    </label>

    <label>
      Processo
      <CasePicker bind:value={caseId} selectedLabel={caseLabel} clientId={clientId}
        onpick={(it) => {
          caseLabel = it?.label ?? "";
          if (isNew && it?.clientId && !clientId) { clientId = it.clientId; clientName = it.clientName ?? ""; }
        }} />
    </label>

    {#if isNew}
      <div class="row2">
        <label>
          <span>Honorários <span class="req" aria-hidden="true">*</span></span>
          <MoneyInput id="ctf-total" bind:value={total} aria-invalid={submitted && !!totalErr} />
          {#if submitted && totalErr}<span class="err">{totalErr}</span>{/if}
        </label>
        <label>
          <span>Data do contrato <span class="req" aria-hidden="true">*</span></span>
          <DateInput id="ctf-signed" bind:value={signedAt} bind:error={signedErr} required />
          {#if signedErr}<span class="err">{signedErr}</span>{/if}
        </label>
      </div>

      {#if total && total > 0}
        <div class="taxes" role="group" aria-label="Tributos somados aos honorários">
          <label class="tax">
            <input type="checkbox" bind:checked={withIbs} />
            <span>IBS/CBS <span class="muted">({(IBS_CBS_BP / 100).toLocaleString("pt-BR")}%)</span></span>
            <output class="box">{formatBRL(price.ibs_cbs)}</output>
          </label>
          <label class="tax">
            <input type="checkbox" bind:checked={withInss} />
            <span>Contribuição previdenciária <span class="muted">({INSS_BP / 100}%)</span></span>
            <output class="box">{formatBRL(price.inss)}</output>
          </label>
          <div class="tax sum">
            <span>Preço ao cliente{price.interest ? " (antes dos juros)" : ""}</span>
            <strong>{formatBRL(price.base)}</strong>
          </div>
        </div>
      {/if}

      <fieldset>
        <legend>Forma de pagamento</legend>
        <div class="seg" role="radiogroup" aria-label="Forma de pagamento">
          <button type="button" role="radio" aria-checked={kind === "avista"} class={{ on: kind === "avista" }}
            onclick={() => (kind = "avista")}>À vista</button>
          <button type="button" role="radio" aria-checked={kind === "parcelado"} class={{ on: kind === "parcelado" }}
            onclick={() => (kind = "parcelado")}>Parcelado</button>
        </div>
      </fieldset>

      {#if kind === "parcelado"}
        <div class="seg interest" role="radiogroup" aria-label="Juros do parcelamento">
          <button type="button" role="radio" aria-checked={!withInterest} class={{ on: !withInterest }}
            onclick={() => (withInterest = false)}>Sem juros</button>
          <button type="button" role="radio" aria-checked={withInterest} class={{ on: withInterest }}
            onclick={() => (withInterest = true)}>Com juros de 1% ao mês</button>
        </div>
        {#if withInterest && total}
          <p class="hint inline">
            Juros simples: 1% × {n} meses = {n}% sobre {formatBRL(price.base)} → <strong>{formatBRL(price.interest)}</strong>.
            Total parcelado: <strong>{formatBRL(price.total)}</strong>.
          </p>
        {/if}
        <div class="row2">
          <label>
            <span>Número de parcelas <span class="req" aria-hidden="true">*</span></span>
            <input id="ctf-count" type="number" min="2" max={MAX} step="1" bind:value={count} aria-invalid={!!countErr} />
            {#if countErr}<span class="err">{countErr}</span>{:else if total}<span class="hint">{n}× de {formatBRL(amounts[0] ?? 0)}{amounts[n - 1] !== amounts[0] ? ` (última ${formatBRL(amounts[n - 1] ?? 0)})` : ""}</span>{/if}
          </label>
          <label class="check top">
            <input type="checkbox" bind:checked={firstPaid} onchange={() => (firstPaidTouched = true)} />
            <span>A 1ª parcela já foi paga</span>
          </label>
        </div>

        {#if !countErr}
          <div class="schedule" role="group" aria-labelledby="ctf-sched">
            <div class="sched-head">
              <span id="ctf-sched">Vencimentos <span class="req" aria-hidden="true">*</span></span>
              <button type="button" class="ghost small" onclick={repeatMonthly} disabled={!dues[0]}
                title="Repete o dia da 1ª parcela nos meses seguintes">Repetir mensalmente</button>
            </div>
            <ol>
              {#each dues.slice(0, n) as _, i (i)}
                <li>
                  <span class="no">{i + 1}ª</span>
                  <DateInput id={`ctf-due-${i}`} bind:value={dues[i]} bind:error={dueErrs[i]} required aria-label={`Vencimento da parcela ${i + 1}`} />
                  <span class="amt">{formatBRL(amounts[i] ?? 0)}</span>
                  <span class="muted st">{i === 0 && firstPaid ? "Recebida" : "A receber"}</span>
                </li>
              {/each}
            </ol>
            {#if submitted && duesErr}<span class="err">{duesErr}</span>{/if}
            <span class="hint">As parcelas em aberto entram como recebíveis futuros na data de cada vencimento.</span>
          </div>
        {/if}
      {:else}
        <div class="row2">
          <label>
            <span>Data do pagamento <span class="req" aria-hidden="true">*</span></span>
            <DateInput id="ctf-due-0" bind:value={dues[0]} bind:error={dueErrs[0]} required />
            {#if dueErrs[0]}<span class="err">{dueErrs[0]}</span>{:else if submitted && duesErr}<span class="err">{duesErr}</span>{/if}
          </label>
          <label class="check top">
            <input type="checkbox" bind:checked={firstPaid} onchange={() => (firstPaidTouched = true)} />
            <span>Já recebido</span>
          </label>
        </div>
      {/if}

      <div class="row2">
        <label>
          <span>Categoria <span class="req" aria-hidden="true">*</span></span>
          <select id="ctf-cat" bind:value={category} aria-invalid={submitted && !!categoryErr}>
            {#each categories as c (c.id)}<option value={c.name}>{c.name}</option>{/each}
          </select>
        </label>
        <label>
          <span>Conta <span class="req" aria-hidden="true">*</span></span>
          <select id="ctf-acc" bind:value={accountId} aria-invalid={submitted && !!accountErr}>
            {#each accounts as a (a.id)}<option value={a.id}>{a.name}</option>{/each}
          </select>
          {#if submitted && accountErr}<span class="err">{accountErr}</span>{/if}
        </label>
      </div>

      <label>
        Meio de pagamento
        <select bind:value={paymentMethod}>
          <option value="">—</option>
          {#each PAYMENT_METHODS as m (m)}<option value={m}>{m}</option>{/each}
        </select>
      </label>
    {/if}

    <fieldset class="clauses">
      <legend>Cláusulas do contrato completo</legend>
      <label>
        Objeto (serviços contratados)
        <textarea bind:value={object} rows="2" maxlength="2000"
          placeholder="Ex.: ajuizamento e acompanhamento de ação revisional de contrato bancário"></textarea>
        <span class="hint">Em branco: “representação … no processo indicado” (ou a descrição, sem processo).</span>
      </label>
      <div class="row2">
        <label>
          Advogado contratado
          <select bind:value={lawyerId}>
            <option value={null}>{caseId ? "Responsável pelo processo" : "— escolha —"}</option>
            {#each lawyers as l (l.id)}<option value={l.id}>{l.name}</option>{/each}
          </select>
        </label>
        <label>
          Foro (comarca)
          <input bind:value={forum} maxlength="100" placeholder="Cidade/UF do cliente" />
        </label>
      </div>
      <div class="row3">
        <label>
          Multa (%)
          <input id="ctf-fine" type="number" min="0" max="20" step="0.5" bind:value={finePct} aria-invalid={!!fineErr} />
          {#if fineErr}<span class="err">{fineErr}</span>{/if}
        </label>
        <label>
          Mora ao mês (%)
          <input id="ctf-late" type="number" min="0" max="10" step="0.1" bind:value={lateInterestPct} aria-invalid={!!lateErr} />
          {#if lateErr}<span class="err">{lateErr}</span>{/if}
        </label>
        <label>
          Correção
          <select bind:value={lateIndex}>
            <option value="IPCA">IPCA</option>
            <option value="INPC">INPC</option>
            <option value="IGP-M">IGP-M</option>
            <option value="">Sem correção</option>
          </select>
        </label>
      </div>
      {#if isNew}
        <label class="check">
          <input type="checkbox" bind:checked={generateText} />
          <span>Ao registrar, gerar o contrato completo e copiar para colar no documento</span>
        </label>
      {/if}
    </fieldset>

    <label>
      Observações
      <textarea bind:value={notes} rows="3" maxlength="2000" placeholder="Cláusulas, reajuste, êxito…"></textarea>
    </label>
  </form>

  {#snippet footer()}
    {#if detail}<button type="button" class="ghost danger" onclick={remove}>Excluir</button>{/if}
    {#if !detail}<span class="kbd-hint muted"><kbd>Ctrl+Enter</kbd> salva</span>{:else}<span class="kbd-hint"></span>{/if}
    {#if detail}
      <button type="button" onclick={saveAndGenerate} disabled={generating}
        title="Salva as cláusulas, gera o contrato completo e copia para a área de transferência">
        <Icon name="copy" size={15} /><span class="nowrap">{generating ? "Gerando…" : "Gerar contrato completo"}</span>
      </button>
    {:else}
      <button type="button" onclick={() => (open = false)}>Cancelar</button>
    {/if}
    <button type="submit" form="contract-form" class="primary" disabled={saving || (!isNew && !detail)}>
      {saving ? "Salvando…" : isNew ? "Registrar contrato" : "Salvar"}
    </button>
  {/snippet}
</SlideOver>

<style>
  form { display: grid; grid-template-columns: minmax(0, 1fr); gap: 1rem; }
  .req { color: var(--danger); }
  .row2 { display: grid; grid-template-columns: 1fr 1fr; gap: 0.75rem; align-items: start; }
  .row3 { display: grid; grid-template-columns: 1fr 1fr 1fr; gap: 0.75rem; align-items: start; }
  .taxes { display: grid; gap: 0.4rem; padding: 0.7rem 0.8rem; background: var(--surface-2); border-radius: var(--radius); }
  .tax { display: grid; grid-template-columns: auto 1fr 8.5rem; gap: 0.6rem; align-items: center; font-size: 0.9rem; cursor: pointer; }
  .tax input { width: auto; margin: 0; }
  .tax .box { border: 1px solid var(--border); border-radius: var(--radius); padding: 0.35rem 0.6rem; text-align: right;
    font-variant-numeric: tabular-nums; background: var(--surface); }
  .tax.sum { grid-template-columns: 1fr auto; cursor: default; border-top: 1px solid var(--border); padding-top: 0.45rem; }
  .tax.sum strong { font-variant-numeric: tabular-nums; }
  .seg.interest { margin-top: -0.4rem; }
  .hint.inline { margin: -0.4rem 0 0; }
  .clauses { border-top: 1px solid var(--border); padding-top: 0.8rem; gap: 0.75rem; }
  .clauses legend { font-weight: 600; float: left; width: 100%; margin-bottom: 0.25rem; }
  fieldset { border: none; margin: 0; padding: 0; display: grid; gap: 0.35rem; }
  legend { padding: 0; margin-bottom: 0.35rem; font-size: 0.9rem; }
  .seg { display: grid; grid-template-columns: 1fr 1fr; gap: 3px; border: 1px solid var(--border); border-radius: var(--radius); padding: 3px; }
  .seg button { border: none; justify-content: center; background: transparent; padding: 0.45rem; font-weight: 500; }
  .seg button.on { color: #fff; font-weight: 650; background: var(--accent); }
  .check { display: flex; gap: 0.5rem; align-items: center; cursor: pointer; }
  .check input { width: auto; margin: 0; }
  .check.top { margin-top: 1.7rem; }
  .schedule { display: grid; gap: 0.4rem; }
  .sched-head { display: flex; align-items: center; justify-content: space-between; font-size: 0.9rem; }
  .schedule ol { list-style: none; margin: 0; padding: 0; display: grid; gap: 0.35rem; max-height: 18rem; overflow: auto; }
  .schedule li { display: grid; grid-template-columns: 2.2rem 9rem 1fr 5.5rem; gap: 0.6rem; align-items: center; }
  .no { color: var(--text-muted); font-variant-numeric: tabular-nums; text-align: right; }
  .amt { text-align: right; font-variant-numeric: tabular-nums; }
  .st { font-size: 0.85rem; }
  .small { font-size: 0.82rem; padding: 0.25rem 0.55rem; gap: 0.3rem; }
  .summary { display: grid; gap: 0.6rem; padding: 0.8rem 0.9rem; background: var(--surface-2); border-radius: var(--radius); }
  .who { display: grid; }
  .who .muted { font-size: 0.85rem; }
  dl { display: flex; flex-wrap: wrap; gap: 0.4rem 1.4rem; margin: 0; }
  dl div { display: grid; }
  dt { font-size: 0.75rem; text-transform: uppercase; letter-spacing: 0.04em; color: var(--text-muted); }
  dd { margin: 0; font-weight: 600; font-variant-numeric: tabular-nums; }
  .pos { color: var(--success); }
  .neg { color: var(--danger); }
  .warn { margin: 0; font-size: 0.85rem; color: var(--warning, #b45309); }
  h3 { font-size: 0.95rem; margin: 0 0 0.5rem; }
  .parcels { list-style: none; margin: 0; padding: 0; border: 1px solid var(--border); border-radius: var(--radius); }
  .parcels li { display: grid; grid-template-columns: 1.2rem 5.4rem 6.6rem minmax(0, 1fr) auto; gap: 0.6rem; align-items: center; padding: 0.4rem 0.6rem; border-bottom: 1px solid var(--border); }
  .parcels li:last-child { border-bottom: none; }
  .parcels li.late { box-shadow: inset 3px 0 0 var(--danger); }
  .parcels .date { font-variant-numeric: tabular-nums; font-size: 0.9rem; }
  .parcels .st { display: flex; gap: 0.4rem; align-items: center; flex-wrap: wrap; }
  .nf { font-size: 0.78rem; white-space: nowrap; }
  .acts { display: flex; gap: 0.1rem; }
  .acts .small { padding: 0.25rem 0.4rem; }
  .hint { font-size: 0.82rem; color: var(--text-muted); margin: 0.4rem 0 0; }
  .danger { color: var(--danger); }
  .nowrap { white-space: nowrap; }
  .kbd-hint { margin-right: auto; font-size: 0.82rem; align-self: center; }
</style>
