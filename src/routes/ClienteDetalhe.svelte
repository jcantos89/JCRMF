<script lang="ts">
  import { untrack } from "svelte";
  import { api, errorMessage, type ClientDetail, type PowersInfo, type Task, type Transaction } from "../lib/api";
  import PowerOfAttorneyForm from "../lib/components/PowerOfAttorneyForm.svelte";
  import TaskForm from "../lib/components/TaskForm.svelte";
  import TaskItem from "../lib/components/TaskItem.svelte";
  import TransactionForm from "../lib/components/TransactionForm.svelte";
  import Badge from "../lib/components/Badge.svelte";
  import CaseForm from "../lib/components/CaseForm.svelte";
  import ClientForm from "../lib/components/ClientForm.svelte";
  import Icon from "../lib/components/Icon.svelte";
  import { confirmDestructive } from "../lib/confirm.svelte";
  import { formatDoc, maskCEP, formatCaseNumber, maskPhone } from "../lib/documents";
  import { formatBRL, formatDate, todayISO } from "../lib/format";
  import { maritalLabel, nationalityLabel } from "../lib/legal";
  import { router } from "../lib/router.svelte";
  import { toast } from "../lib/toast.svelte";
  import { ui } from "../lib/ui.svelte";

  let { id }: { id: number } = $props();

  const today = todayISO();
  function age(birth: string): number {
    const [y, m, d] = birth.split("-").map(Number);
    const [ty, tm, td] = today.split("-").map(Number);
    return ty - y - (tm < m || (tm === m && td < d) ? 1 : 0);
  }
  const isBirthday = (birth: string) => birth.slice(5) === today.slice(5);
  async function charge(txId: number) {
    try {
      await api.whatsapp.charge(txId);
    } catch (err) {
      toast(errorMessage(err), "error");
    }
  }
  async function sendBirthday(clientId: number) {
    try {
      await api.whatsapp.birthday(clientId);
    } catch (err) {
      toast(errorMessage(err), "error");
    }
  }

  let data = $state<ClientDetail | null>(null);
  let taskList = $state<Task[]>([]);
  let taskEditOpen = $state(false);
  let taskEditing = $state<Task | null>(null);
  let c = $derived(data?.client);
  let notFound = $state(false);
  let editOpen = $state(false);
  type Tab = "processos" | "tarefas" | "financeiro";
  let tab = $state<Tab>("processos");
  let txOpen = $state(false);
  let txEditing = $state<Transaction | null>(null);

  async function openTx(txId: number | null) {
    try {
      txEditing = txId ? await api.finance.get(txId) : null;
      txOpen = true;
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }

  // ---- Ferramentas: procuração e declaração de hipossuficiência
  let powersInfo = $state<PowersInfo | null>(null);
  let poaOpen = $state(false);
  let toolsOpen = $state(false);
  let toolsBtn = $state<HTMLButtonElement>();
  let toolsMenu = $state<HTMLElement>();

  const poa = $derived(powersInfo?.last ?? null);
  const powerLabel = (k: string) => powersInfo?.catalog.find(([key]) => key === k)?.[1] ?? k;

  function openTools() {
    toolsOpen = !toolsOpen;
    if (toolsOpen) setTimeout(() => toolsMenu?.querySelector<HTMLElement>("button")?.focus());
  }

  function closeTools(focusBack = true) {
    toolsOpen = false;
    if (focusBack) toolsBtn?.focus();
  }

  function toolsKey(e: KeyboardEvent) {
    const items = [...(toolsMenu?.querySelectorAll<HTMLElement>("button") ?? [])];
    const i = items.indexOf(document.activeElement as HTMLElement);
    if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); closeTools(); }
    else if (e.key === "ArrowDown") { e.preventDefault(); items[(i + 1) % items.length]?.focus(); }
    else if (e.key === "ArrowUp") { e.preventDefault(); items[(i - 1 + items.length) % items.length]?.focus(); }
    else if (e.key === "Tab") closeTools(false);
  }

  function toolPoa() {
    closeTools(false);
    poaOpen = true;
  }

  async function toolHardship() {
    closeTools();
    try {
      const d = await api.documents.hardship(id);
      if (d.missing.length) {
        toast(`Declaração copiada — cole com Ctrl+V. Faltam no cadastro: ${d.missing.join(", ")}.`, "info", 9000);
      } else {
        toast("Declaração de hipossuficiência copiada — é só colar (Ctrl+V).");
      }
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }

  async function load() {
    try {
      [data, taskList, powersInfo] = await Promise.all([
        api.clients.detail(id),
        api.tasks.list({ client_id: id, include_done: true }),
        api.documents.powersInfo(id).catch(() => null),
      ]);
      notFound = false;
    } catch (e) {
      if ((e as { code?: string })?.code === "not_found") notFound = true;
      else toast(errorMessage(e), "error");
    }
  }

  $effect(() => {
    void id;
    data = null;
    load();
  });

  // Recarrega quando algo muda fora daqui (ex.: tarefa rápida, conclusão de tarefa).
  let seenVersion = ui.dataVersion;
  $effect(() => {
    const v = ui.dataVersion;
    if (v !== seenVersion) {
      seenVersion = v;
      untrack(load);
    }
  });

  // Tarefa rápida (Ctrl+Shift+T) nesta ficha já vem vinculada ao cliente.
  $effect(() => {
    const cl = c;
    if (!cl) return;
    ui.taskContext = { client_id: cl.id, client_name: cl.name };
    return () => (ui.taskContext = null);
  });

  // Ctrl+N → novo cliente (consistente em todo o app); Ctrl+E → editar este.
  let newOpen = $state(false);
  let caseOpen = $state(false);
  $effect(() => {
    const r = ui.newRequest;
    if (r && r.section === "clientes") {
      ui.newRequest = null; // consome o pedido
      newOpen = true;
    }
  });

  function onWindowKey(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && !e.shiftKey && e.key.toLowerCase() === "e" && data && !newOpen) {
      e.preventDefault();
      editOpen = true;
    }
  }

  async function toggleArchive() {
    if (!data) return;
    try {
      const c = await api.clients.setArchived(id, !data.client.archived);
      toast(c.archived ? "Cliente arquivado." : "Cliente reativado.");
      await load();
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }

  async function copyQualification() {
    try {
      const q = await api.clients.copyQualification(id);
      if (q.missing.length) {
        toast(`Qualificação copiada, mas faltam no cadastro: ${q.missing.join(", ")}.`, "info", 7000);
      } else {
        toast("Qualificação copiada. É só colar na peça (Ctrl+V).");
      }
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }

  async function remove() {
    if (!data) return;
    const ok = await confirmDestructive(
      "Excluir cliente?",
      `“${data.client.name}” será excluído permanentemente. Esta ação não pode ser desfeita.`,
    );
    if (!ok) return;
    try {
      await api.clients.remove(id);
      toast("Cliente excluído.");
      router.go("clientes");
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }

  const tabs: { id: Tab; label: string }[] = [
    { id: "processos", label: "Processos" },
    { id: "tarefas", label: "Tarefas" },
    { id: "financeiro", label: "Financeiro" },
  ];
  const counts = $derived({
    processos: data?.cases.length ?? 0,
    tarefas: taskList.filter((t) => t.status !== "Concluída").length,
    financeiro: data?.transactions.length ?? 0,
  });

  function tabKey(e: KeyboardEvent) {
    const i = tabs.findIndex((t) => t.id === tab);
    let n = i;
    if (e.key === "ArrowRight") n = (i + 1) % tabs.length;
    else if (e.key === "ArrowLeft") n = (i - 1 + tabs.length) % tabs.length;
    else return;
    e.preventDefault();
    tab = tabs[n].id;
    document.getElementById(`tab-${tab}`)?.focus();
  }

  const dueClass = (due: string | null, status: string) =>
    status === "Concluída" || !due ? "" : due < today ? "overdue" : due === today ? "today" : "";
</script>

<svelte:window onkeydown={onWindowKey} />

<div class="page">
  <a class="back" href="#/clientes"><span aria-hidden="true">←</span> Clientes</a>

  {#if notFound}
    <div class="card"><p>Cliente não encontrado. Ele pode ter sido excluído.</p></div>
  {:else if !data || !c}
    <p class="muted">Carregando…</p>
  {:else}
    <div class="page-head head-client">
      <div>
        <h1>{c.name}</h1>
        <p class="meta muted">
          <Badge label={c.kind === "PF" ? "Pessoa Física" : "Pessoa Jurídica"} tone="slate" />
          {#if c.cpf_cnpj}<span>{c.kind === "PF" ? "CPF" : "CNPJ"} {formatDoc(c.cpf_cnpj)}</span>{/if}
          {#if c.archived}<Badge label="Arquivado" />{/if}
          <span>Cliente desde {formatDate(c.created_at)}</span>
        </p>
      </div>
      <div class="actions">
        <button class="ghost danger-text" onclick={remove}>Excluir</button>
        <button onclick={toggleArchive}>{c.archived ? "Reativar" : "Arquivar"}</button>
        <button onclick={copyQualification} title="Copia a qualificação completa para colar em petições">
          <Icon name="copy" size={15} /> Copiar qualificação
        </button>
        <div class="tools">
          <button bind:this={toolsBtn} onclick={openTools} aria-haspopup="menu" aria-expanded={toolsOpen}>
            <Icon name="tool" size={15} /> Ferramentas <span aria-hidden="true" class="caret">▾</span>
          </button>
          {#if toolsOpen}
            <div class="scrim-menu" onclick={() => closeTools(false)} aria-hidden="true"></div>
            <div class="menu card" role="menu" tabindex="-1" bind:this={toolsMenu} onkeydown={toolsKey}>
              <button role="menuitem" onclick={toolPoa}>
                <strong>Gerar procuração</strong>
                <span class="muted">Escolha advogados e poderes; o texto vai para a área de transferência.</span>
              </button>
              <button role="menuitem" onclick={toolHardship}>
                <strong>Declaração de hipossuficiência</strong>
                <span class="muted">Copia pronta para colar, com a cidade do cliente e a data de hoje.</span>
              </button>
            </div>
          {/if}
        </div>
        <button class="primary" onclick={() => (editOpen = true)} aria-keyshortcuts="Control+E" title="Editar (Ctrl+E)">Editar</button>
      </div>
    </div>

    <div class="top">
      <section class="card info" aria-label="Dados de contato">
        <dl>
          <dt>E-mail</dt><dd>{#if c.email}<a href={`mailto:${c.email}`}>{c.email}</a>{:else}—{/if}</dd>
          <dt>Telefone</dt><dd>{maskPhone(c.phone ?? "") || "—"}</dd>
          <dt>Endereço</dt>
          <dd>
            {#if c.address || c.city}
              {c.address ?? ""}{c.address && c.city ? " — " : ""}{c.city ?? ""}{c.state ? `/${c.state}` : ""}
              {#if c.cep}<span class="muted"> · CEP {maskCEP(c.cep)}</span>{/if}
            {:else}—{/if}
          </dd>
          {#if c.kind === "PF" && c.birth_date}
            <dt>Nascimento</dt>
            <dd>
              {formatDate(c.birth_date)} <span class="muted">· {age(c.birth_date)} anos</span>
              {#if isBirthday(c.birth_date)}
                <span class="bday"><Icon name="cake" size={14} /> Aniversário hoje</span>
                <button class="ghost small wa" onclick={() => sendBirthday(c.id)}><Icon name="chat" size={14} /> Parabéns no WhatsApp</button>
              {/if}
            </dd>
          {/if}
          {#if c.kind === "PJ"}
            <dt>Administrador</dt>
            <dd>
              {#if c.rep_name}
                {c.rep_name}<span class="muted">{c.rep_role ? ` · ${c.rep_role}` : ""}{c.rep_cpf ? ` · CPF ${formatDoc(c.rep_cpf)}` : ""}</span>
              {:else}<span class="muted">Não informado — necessário para procuração e declaração.</span>{/if}
            </dd>
          {/if}
          {#if c.kind === "PF"}
            <dt>Qualificação</dt>
            <dd>
              {[
                c.nationality ? nationalityLabel(c.nationality, c.sex) : null,
                maritalLabel(c.marital_status, c.sex) || null,
                c.profession,
              ].filter(Boolean).join(", ") || "—"}
              {#if c.rg}<span class="muted"> · RG {c.rg}{c.rg_issuer ? ` ${c.rg_issuer}` : ""}</span>{/if}
            </dd>
          {/if}
          {#if poa}
            <dt>Procuração</dt>
            <dd>
              <span class="muted small">Gerada em {formatDate(poa.created_at)} · {poa.lawyer_names.join(", ")}</span>
              <ul class="powers" aria-label="Poderes na procuração">
                {#each poa.powers as k (k)}<li><Icon name="check" size={13} />{powerLabel(k)}</li>{/each}
                {#if poa.special}<li class="special" title={poa.special}><Icon name="check" size={13} /><span>{poa.special}</span></li>{/if}
              </ul>
            </dd>
          {/if}
          {#if c.notes}<dt>Observações internas</dt><dd class="notes">{c.notes}</dd>{/if}
        </dl>
      </section>

      <section class="card fin" aria-label="Resumo financeiro do cliente">
        <div><span class="muted">Recebido</span><strong class={{ pos: data.finance.received > 0 }}>{formatBRL(data.finance.received)}</strong></div>
        <div><span class="muted">A receber</span><strong>{formatBRL(data.finance.to_receive)}</strong></div>
        <div><span class="muted">Despesas</span><strong>{formatBRL(data.finance.paid + data.finance.to_pay)}</strong></div>
        <div><span class="muted" title="Recebido − despesas pagas">Resultado realizado</span>
          <strong class={{ pos: data.finance.result > 0, neg: data.finance.result < 0 }}>{formatBRL(data.finance.result)}</strong></div>
      </section>
    </div>

    <div class="tabs" role="tablist" aria-label="Vínculos do cliente" tabindex="-1" onkeydown={tabKey}>
      {#each tabs as t (t.id)}
        <button role="tab" id={`tab-${t.id}`} aria-selected={tab === t.id} aria-controls="tabpanel"
          tabindex={tab === t.id ? 0 : -1} class={{ on: tab === t.id }} onclick={() => (tab = t.id)}>
          {t.label} <span class="count">{counts[t.id]}</span>
        </button>
      {/each}
    </div>

    <div class="card list" role="tabpanel" id="tabpanel" aria-labelledby={`tab-${tab}`}>
      {#if tab === "processos"}
        <div class="tabbar">
          <button class="ghost" onclick={() => (caseOpen = true)}>+ Novo processo para este cliente</button>
        </div>
        {#if data.cases.length === 0}
          <p class="muted empty">Nenhum processo para este cliente.</p>
        {:else}
          <ul>
            {#each data.cases as k (k.id)}
              <li>
                <a class="grow case-link" href={`#/processos/${k.id}`}>
                  <div class="mono">{k.number ? formatCaseNumber(k.number) : "Sem número"}</div>
                  <div class="sub muted">{k.area} · {k.court ?? "—"}{k.opposing_party ? ` · × ${k.opposing_party}` : ""}</div>
                </a>
                <Badge label={k.status} />
              </li>
            {/each}
          </ul>
        {/if}
      {:else if tab === "tarefas"}
        <div class="tabbar">
          <button class="ghost" onclick={() => (ui.quickTaskOpen = true)}>+ Nova tarefa para este cliente</button>
        </div>
        {#if taskList.length === 0}
          <p class="muted empty">Nenhuma tarefa vinculada.</p>
        {:else}
          <ul>
            {#each taskList as t (t.id)}
              <TaskItem task={t} {today} onedit={(x) => { taskEditing = x; taskEditOpen = true; }} />
            {/each}
          </ul>
        {/if}
      {:else}
        <div class="tabbar">
          <button class="ghost" onclick={() => openTx(null)}>+ Novo lançamento para este cliente</button>
        </div>
        {#if data.transactions.length === 0}
          <p class="muted empty">Nenhum lançamento financeiro vinculado.</p>
        {:else}
          <ul>
            {#each data.transactions as x (x.id)}
              <li>
                <div class="date muted">{formatDate(x.date)}</div>
                <button class="grow txlink" onclick={() => openTx(x.id)}>
                  <div>{x.description ?? x.category}</div>
                  <div class="sub muted">{x.category}</div>
                </button>
                {#if x.direction === "in" && x.status === "Previsto" && x.date < today}
                  <button class="ghost small wa" onclick={() => charge(x.id)}
                    title="Abrir o WhatsApp do cliente com a mensagem de cobrança pronta">
                    <Icon name="chat" size={14} /> Cobrar
                  </button>
                  <Badge label="Em atraso" tone="red" />
                {:else}
                  <Badge label={x.status} />
                {/if}
                <strong class={["amount", x.direction === "in" ? "pos" : "neg"]}>
                  {x.direction === "in" ? "+" : "−"} {formatBRL(x.amount_cents)}
                </strong>
              </li>
            {/each}
          </ul>
        {/if}
      {/if}
    </div>
  {/if}
</div>

<ClientForm bind:open={editOpen} client={data?.client ?? null} onsaved={() => load()} />
<TaskForm bind:open={taskEditOpen} task={taskEditing} />
{#if c}
  <PowerOfAttorneyForm bind:open={poaOpen} clientId={c.id} clientName={c.name}
    onsaved={(p) => powersInfo && (powersInfo = { ...powersInfo, last: p })} />
{/if}
<TransactionForm bind:open={txOpen} tx={txEditing} preset={c ? { client_id: c.id, client_name: c.name } : null} />
<CaseForm bind:open={caseOpen} presetClient={c ? { id: c.id, name: c.name } : null}
  onsaved={(k) => router.go("processos", k.id)} />
<ClientForm bind:open={newOpen} onsaved={(nc) => router.go("clientes", nc.id)} />

<style>
  .back { display: inline-block; margin-bottom: 0.75rem; text-decoration: none; color: var(--text-muted); font-size: 0.92rem; }
  .back:hover { color: var(--accent); }
  .meta { display: flex; flex-wrap: wrap; gap: 0.6rem; align-items: center; }
  .head-client { flex-wrap: wrap; }
  .head-client > div:first-child { flex: 1 1 16rem; min-width: 0; }
  .actions { display: flex; gap: 0.5rem; flex-wrap: wrap; justify-content: flex-end; align-items: center; flex: 0 0 auto; margin-left: auto; }
  .actions > button, .tools > button { white-space: nowrap; }
  .danger-text { color: var(--danger); }
  .tools { position: relative; }
  .caret { font-size: 0.75rem; opacity: 0.7; }
  .scrim-menu { position: fixed; inset: 0; z-index: 30; }
  .menu {
    position: absolute; right: 0; top: calc(100% + 4px); z-index: 31; width: 21rem; padding: 0.35rem;
    display: grid; gap: 2px; box-shadow: var(--shadow);
  }
  .menu button {
    border: none; background: transparent; display: grid; gap: 0.1rem; text-align: left; justify-items: start;
    padding: 0.55rem 0.65rem; border-radius: var(--radius);
  }
  .menu button:hover, .menu button:focus-visible { background: var(--surface-2); outline: none; }
  .menu button span { font-size: 0.8rem; font-weight: 400; }
  .small { font-size: 0.82rem; }
  ul.powers { display: flex; flex-wrap: wrap; gap: 0.3rem; margin-top: 0.35rem; }
  ul.powers li {
    display: inline-flex; align-items: center; gap: 0.25rem; padding: 0.08rem 0.5rem; border: none;
    border-radius: 999px; font-size: 0.8rem; background: color-mix(in srgb, var(--accent) 12%, transparent);
    color: var(--accent);
  }
  ul.powers li.special { max-width: 100%; }
  ul.powers li.special span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .top { display: grid; grid-template-columns: 1.4fr 1fr; gap: 1rem; margin-bottom: 1.25rem; }
  dl { display: grid; grid-template-columns: max-content 1fr; gap: 0.45rem 1.25rem; margin: 0; }
  dt { color: var(--text-muted); font-size: 0.9rem; }
  dd { margin: 0; }
  .notes { white-space: pre-wrap; }
  .fin { display: grid; grid-template-columns: 1fr 1fr; gap: 0.9rem 1rem; align-content: center; }
  .fin div { display: grid; gap: 0.1rem; }
  .fin span { font-size: 0.85rem; }
  .fin strong { font-size: 1.15rem; font-variant-numeric: tabular-nums; }
  .pos { color: var(--success); }
  .neg { color: var(--danger); }
  .tabs { display: flex; gap: 0.25rem; border-bottom: 1px solid var(--border); margin-bottom: 0.75rem; }
  .tabs button { border: none; border-radius: 0; background: transparent; padding: 0.55rem 0.9rem; border-bottom: 2px solid transparent; margin-bottom: -1px; color: var(--text-muted); font-weight: 500; }
  .tabs button.on { color: var(--accent); border-bottom-color: var(--accent); }
  .count { background: var(--surface-2); border-radius: 999px; padding: 0 0.45rem; font-size: 0.78rem; color: var(--text-muted); }
  .list { padding: 0; }
  ul { list-style: none; margin: 0; padding: 0; }
  li { display: flex; align-items: center; gap: 0.75rem; padding: 0.7rem 1rem; border-bottom: 1px solid var(--border); }
  li:last-child { border-bottom: none; }
  .grow { flex: 1; min-width: 0; }
  .sub { font-size: 0.85rem; }
  .mono { font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; font-size: 0.92rem; }
  .date { width: 6rem; font-variant-numeric: tabular-nums; font-size: 0.9rem; }
  .amount { min-width: 9rem; text-align: right; font-variant-numeric: tabular-nums; }
  .empty { padding: 1.25rem; margin: 0; }
  .tabbar { display: flex; justify-content: flex-end; padding: 0.4rem 0.6rem; border-bottom: 1px solid var(--border); }
  .case-link { color: inherit; text-decoration: none; }
  .case-link:hover .mono { color: var(--accent); }
  @media (max-width: 1050px) { .top { grid-template-columns: 1fr; } }
  .wa { display: inline-flex; align-items: center; gap: 0.3rem; color: #128c7e; font-weight: 600; }
  .bday { display: inline-flex; align-items: center; gap: 0.25rem; color: var(--accent); font-weight: 600; margin: 0 0.4rem; }
  .txlink { border: none; background: none; padding: 0; text-align: left; font: inherit; color: inherit; cursor: pointer; display: block; }
  .txlink:hover { background: none; color: var(--accent); }
</style>
