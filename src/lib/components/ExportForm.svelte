<script lang="ts">
  // Exportação das finanças para o contador: XML (livro-caixa completo) ou CSV do Carnê-Leão Web.
  import { api, errorMessage } from "../api";
  import { todayISO } from "../format";
  import { toast } from "../toast.svelte";
  import DateInput from "./DateInput.svelte";
  import SlideOver from "./SlideOver.svelte";

  let { open = $bindable(false) }: { open: boolean } = $props();

  type Format = "xml" | "carne_leao";
  const thisYear = Number(todayISO().slice(0, 4));
  const years = Array.from({ length: 6 }, (_, i) => thisYear - i);

  let format = $state<Format>("xml");
  let scope = $state<"ano" | "personalizado">("ano");
  let year = $state(thisYear);
  let from = $state("");
  let to = $state("");
  let fromErr = $state("");
  let toErr = $state("");
  let busy = $state(false);

  $effect(() => {
    if (!open) return;
    from = `${thisYear}-01-01`;
    to = todayISO();
  });

  const range = $derived(scope === "ano" ? { from: `${year}-01-01`, to: `${year}-12-31` } : { from, to });
  const rangeErr = $derived(
    scope === "personalizado"
      ? fromErr || toErr || (!from || !to ? "Informe as duas datas." : from > to ? "A data inicial é depois da final." : "")
      : "",
  );
  const yearErr = $derived(
    format === "carne_leao" && range.from.slice(0, 4) !== range.to.slice(0, 4)
      ? "O Carnê-Leão importa um ano por vez: escolha datas do mesmo ano."
      : "",
  );

  async function submit(e?: Event) {
    e?.preventDefault();
    if (rangeErr || yearErr) return;
    busy = true;
    try {
      const r = await api.finance.exportBooks(format, range.from, range.to);
      if (r) {
        const plural = (n: number, s: string) => `${n} ${s}${n === 1 ? "" : "s"}`;
        let msg = `${plural(r.rows, "lançamento")} exportado${r.rows === 1 ? "" : "s"}${r.files > 1 ? ` em ${r.files} arquivos` : ""}.`;
        if (r.skipped_no_doc)
          msg += ` ${plural(r.skipped_no_doc, "recebimento")} sem CPF/CNPJ do cliente ${r.skipped_no_doc === 1 ? "ficou" : "ficaram"} de fora.`;
        if (r.skipped_expenses) msg += ` ${plural(r.skipped_expenses, "despesa")} sem conta no plano padrão: confira com o contador.`;
        toast(msg, r.skipped_no_doc ? "info" : "success", r.skipped_no_doc || r.skipped_expenses ? 10000 : undefined);
        open = false;
      }
    } catch (err) {
      toast(errorMessage(err), "error");
    } finally {
      busy = false;
    }
  }
</script>

<SlideOver bind:open title="Exportar para o contador" onsubmitshortcut={() => submit()}>
  <form id="export-form" onsubmit={submit} novalidate>
    <fieldset>
      <legend>Formato</legend>
      <label class="opt">
        <input type="radio" name="fmt" value="xml" bind:group={format} data-autofocus />
        <span>
          <strong>XML — livro-caixa completo</strong>
          <span class="hint">Receitas e despesas, recebidas e a receber, com cliente, CPF/CNPJ, processo, parcela e NFS-e.
            Formato aberto, aceito por sistemas contábeis e planilhas.</span>
        </span>
      </label>
      <label class="opt">
        <input type="radio" name="fmt" value="carne_leao" bind:group={format} />
        <span>
          <strong>CSV — Carnê-Leão Web (Receita Federal)</strong>
          <span class="hint">Leiaute oficial de “Importar Escrituração”. Honorários recebidos (trabalho não assalariado,
            ocupação Advogado) com o CPF ou CNPJ do cliente, e despesas de aluguel, material de escritório e salários
            como livro-caixa. Gera arquivos separados de rendimentos e pagamentos, com até 1.000 linhas cada.</span>
        </span>
      </label>
    </fieldset>

    <fieldset>
      <legend>Período</legend>
      <div class="seg" role="radiogroup" aria-label="Período">
        <button type="button" role="radio" aria-checked={scope === "ano"} class={{ on: scope === "ano" }} onclick={() => (scope = "ano")}>Ano</button>
        <button type="button" role="radio" aria-checked={scope === "personalizado"} class={{ on: scope === "personalizado" }}
          onclick={() => (scope = "personalizado")}>Personalizado</button>
      </div>
      {#if scope === "ano"}
        <label>
          Ano-calendário
          <select bind:value={year}>
            {#each years as y (y)}<option value={y}>{y}</option>{/each}
          </select>
        </label>
      {:else}
        <div class="row2">
          <label>De <DateInput bind:value={from} bind:error={fromErr} required /></label>
          <label>Até <DateInput bind:value={to} bind:error={toErr} required /></label>
        </div>
      {/if}
      {#if rangeErr}<span class="err">{rangeErr}</span>{:else if yearErr}<span class="err">{yearErr}</span>{/if}
    </fieldset>

    <p class="hint">O arquivo contém nomes e documentos de clientes: guarde e envie com cuidado.</p>
  </form>

  {#snippet footer()}
    <button type="button" onclick={() => (open = false)}>Cancelar</button>
    <button type="submit" form="export-form" class="primary" disabled={busy || !!rangeErr || !!yearErr}>
      {busy ? "Exportando…" : "Exportar…"}
    </button>
  {/snippet}
</SlideOver>

<style>
  form { display: grid; gap: 1.2rem; }
  fieldset { border: none; margin: 0; padding: 0; display: grid; gap: 0.6rem; }
  legend { padding: 0; margin-bottom: 0.5rem; font-weight: 600; }
  .opt { display: grid; grid-template-columns: auto 1fr; gap: 0.6rem; align-items: start; cursor: pointer; padding: 0.6rem 0.7rem; border: 1px solid var(--border); border-radius: var(--radius); }
  .opt:has(input:checked) { border-color: var(--accent); background: var(--surface-2); }
  .opt input { width: auto; margin: 0.2rem 0 0; }
  .opt > span { display: grid; gap: 0.2rem; }
  .hint { font-size: 0.83rem; color: var(--text-muted); margin: 0; }
  .seg { display: grid; grid-template-columns: 1fr 1fr; gap: 3px; border: 1px solid var(--border); border-radius: var(--radius); padding: 3px; }
  .seg button { border: none; justify-content: center; background: transparent; padding: 0.4rem; font-weight: 500; }
  .seg button.on { color: #fff; font-weight: 650; background: var(--accent); }
  .row2 { display: grid; grid-template-columns: 1fr 1fr; gap: 0.75rem; align-items: start; }
</style>
