<script lang="ts">
  import { api, errorMessage, type Account } from "../api";
  import { confirmDestructive } from "../confirm.svelte";
  import { toast } from "../toast.svelte";
  import { ui } from "../ui.svelte";
  import MoneyInput from "./MoneyInput.svelte";
  import SlideOver from "./SlideOver.svelte";

  let { open = $bindable(false), account = null }: { open: boolean; account?: Account | null } = $props();

  let name = $state("");
  let kind = $state<"cash" | "bank">("bank");
  let opening = $state<number | null>(null);
  let saving = $state(false);
  let submitted = $state(false);

  $effect(() => {
    if (!open) return;
    name = account?.name ?? "";
    kind = account?.kind ?? "bank";
    opening = account?.opening_balance || null;
    submitted = false;
  });

  const nameErr = $derived(name.trim() ? "" : "Informe o nome da conta.");

  async function submit(e?: Event) {
    e?.preventDefault();
    submitted = true;
    if (nameErr) return document.getElementById("af-name")?.focus();
    saving = true;
    try {
      const input = { name, kind, opening_balance: opening ?? 0 };
      if (account) await api.finance.updateAccount(account.id, input);
      else await api.finance.createAccount(input);
      toast(account ? "Conta atualizada." : "Conta criada.");
      open = false;
      ui.dataChanged();
    } catch (err) {
      toast(errorMessage(err), "error");
    } finally {
      saving = false;
    }
  }

  async function toggleArchive() {
    if (!account) return;
    try {
      await api.finance.setAccountArchived(account.id, !account.archived);
      toast(account.archived ? "Conta reativada." : "Conta arquivada.");
      open = false;
      ui.dataChanged();
    } catch (err) {
      toast(errorMessage(err), "error");
    }
  }

  async function remove() {
    if (!account) return;
    if (!(await confirmDestructive("Excluir conta?", `A conta “${account.name}” será excluída.`))) return;
    try {
      await api.finance.removeAccount(account.id);
      toast("Conta excluída.");
      open = false;
      ui.dataChanged();
    } catch (err) {
      toast(errorMessage(err), "error");
    }
  }
</script>

<SlideOver bind:open title={account ? "Editar conta" : "Nova conta"} onsubmitshortcut={() => submit()}>
  <form id="account-form" onsubmit={submit} novalidate>
    <label>
      <span>Nome <span class="req" aria-hidden="true">*</span></span>
      <input id="af-name" data-autofocus bind:value={name} maxlength="80" autocomplete="off"
        placeholder="Ex.: Banco do Brasil — PJ" aria-invalid={submitted && !!nameErr} />
      {#if submitted && nameErr}<span class="err">{nameErr}</span>{/if}
    </label>
    <label>
      Tipo
      <select bind:value={kind}>
        <option value="bank">Conta bancária</option>
        <option value="cash">Caixa (dinheiro)</option>
      </select>
    </label>
    <label>
      Saldo inicial
      <MoneyInput bind:value={opening} />
      <span class="hint">Saldo na data em que você começou a usar o sistema.</span>
    </label>
  </form>

  {#snippet footer()}
    {#if account}
      {#if account.tx_count === 0}
        <button type="button" class="ghost danger" onclick={remove}>Excluir</button>
      {/if}
      <button type="button" class="ghost" onclick={toggleArchive}>{account.archived ? "Reativar" : "Arquivar"}</button>
    {/if}
    <span class="spacer"></span>
    <button type="button" onclick={() => (open = false)}>Cancelar</button>
    <button type="submit" form="account-form" class="primary" disabled={saving}>
      {saving ? "Salvando…" : account ? "Salvar" : "Criar conta"}
    </button>
  {/snippet}
</SlideOver>

<style>
  form { display: grid; gap: 1rem; }
  .req { color: var(--danger); }
  .danger { color: var(--danger); }
  .spacer { margin-right: auto; }
</style>
