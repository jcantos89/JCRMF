<script lang="ts">
  // Financeiro: Lançamentos · Contas · Categorias · Resultados (aba no hash: #/financeiro/contas).
  import type { Account, Transaction } from "../lib/api";
  import AccountForm from "../lib/components/AccountForm.svelte";
  import Icon from "../lib/components/Icon.svelte";
  import TransactionForm from "../lib/components/TransactionForm.svelte";
  import { router } from "../lib/router.svelte";
  import { ui } from "../lib/ui.svelte";
  import Categorias from "./financeiro/Categorias.svelte";
  import Contas from "./financeiro/Contas.svelte";
  import Lancamentos from "./financeiro/Lancamentos.svelte";
  import Resultados from "./financeiro/Resultados.svelte";

  type Tab = "lancamentos" | "contas" | "categorias" | "resultados";
  const TABS: { id: Tab; label: string }[] = [
    { id: "lancamentos", label: "Lançamentos" },
    { id: "contas", label: "Contas" },
    { id: "categorias", label: "Categorias" },
    { id: "resultados", label: "Resultados" },
  ];
  const tab = $derived<Tab>(TABS.find((t) => t.id === router.param)?.id ?? "lancamentos");
  const go = (t: Tab) => router.go("financeiro", t === "lancamentos" ? undefined : t);

  let txOpen = $state(false);
  let editingTx = $state<Transaction | null>(null);
  let accOpen = $state(false);
  let editingAcc = $state<Account | null>(null);

  function newTx() {
    editingTx = null;
    txOpen = true;
  }
  function editTx(t: Transaction) {
    editingTx = t;
    txOpen = true;
  }
  function newAcc() {
    editingAcc = null;
    accOpen = true;
  }
  function editAcc(a: Account) {
    editingAcc = a;
    accOpen = true;
  }

  // Ctrl+N / paleta "Novo lançamento"
  $effect(() => {
    const r = ui.newRequest;
    if (r && r.section === "financeiro") {
      ui.newRequest = null;
      if (tab === "contas") newAcc();
      else newTx();
    }
  });

  function tabKey(e: KeyboardEvent) {
    const i = TABS.findIndex((t) => t.id === tab);
    let n = i;
    if (e.key === "ArrowRight") n = (i + 1) % TABS.length;
    else if (e.key === "ArrowLeft") n = (i - 1 + TABS.length) % TABS.length;
    else return;
    e.preventDefault();
    go(TABS[n].id);
    queueMicrotask(() => document.getElementById(`ftab-${TABS[n].id}`)?.focus());
  }
</script>

<div class="page">
  <div class="page-head">
    <div>
      <h1>Financeiro</h1>
      <p class="muted">Receitas, despesas, saldos e resultado por cliente e processo.</p>
    </div>
    {#if tab === "contas"}
      <button class="primary" onclick={newAcc} aria-keyshortcuts="Control+N"><Icon name="plus" size={16} />Nova conta</button>
    {:else}
      <button class="primary" onclick={newTx} aria-keyshortcuts="Control+N"><Icon name="plus" size={16} />Novo lançamento</button>
    {/if}
  </div>

  <div class="tabs" role="tablist" aria-label="Seções do financeiro" tabindex="-1" onkeydown={tabKey}>
    {#each TABS as t (t.id)}
      <button role="tab" id={`ftab-${t.id}`} aria-selected={tab === t.id} aria-controls="fin-panel"
        tabindex={tab === t.id ? 0 : -1} class={{ on: tab === t.id }} onclick={() => go(t.id)}>{t.label}</button>
    {/each}
  </div>

  <div role="tabpanel" id="fin-panel" aria-labelledby={`ftab-${tab}`}>
    {#if tab === "lancamentos"}
      <Lancamentos onedit={editTx} onnew={newTx} />
    {:else if tab === "contas"}
      <Contas onedit={editAcc} />
    {:else if tab === "categorias"}
      <Categorias />
    {:else}
      <Resultados />
    {/if}
  </div>
</div>

<TransactionForm bind:open={txOpen} tx={editingTx} />
<AccountForm bind:open={accOpen} account={editingAcc} />

<style>
  .tabs { display: flex; gap: 0.25rem; border-bottom: 1px solid var(--border); margin-bottom: 1rem; }
  .tabs button { border: none; border-radius: 0; background: transparent; padding: 0.55rem 0.9rem; border-bottom: 2px solid transparent; margin-bottom: -1px; color: var(--text-muted); font-weight: 500; }
  .tabs button.on { color: var(--accent); border-bottom-color: var(--accent); }
</style>
