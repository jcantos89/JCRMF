<script lang="ts">
  // Tela inicial: o que precisa de atenção hoje (prazos, vencimentos) e como está o caixa.
  import { untrack } from "svelte";
  import { api, errorMessage, type Overview, type Task, type Transaction } from "../lib/api";
  import EmptyState from "../lib/components/EmptyState.svelte";
  import Icon from "../lib/components/Icon.svelte";
  import MonthlyChart from "../lib/components/MonthlyChart.svelte";
  import TaskForm from "../lib/components/TaskForm.svelte";
  import TaskItem from "../lib/components/TaskItem.svelte";
  import TransactionForm from "../lib/components/TransactionForm.svelte";
  import { greeting, monthLong } from "../lib/chart";
  import { formatCaseNumber } from "../lib/documents";
  import { isOverdue, settledStatus, signed } from "../lib/finance";
  import { fin } from "../lib/finance-state.svelte";
  import { formatBRL, formatDate, relativeDays } from "../lib/format";
  import { router } from "../lib/router.svelte";
  import { toast } from "../lib/toast.svelte";
  import { ui } from "../lib/ui.svelte";

  let data = $state<Overview | null>(null);
  let taskOpen = $state(false);
  let taskEditing = $state<Task | null>(null);
  let txOpen = $state(false);
  let txEditing = $state<Transaction | null>(null);

  async function load() {
    try {
      data = await api.dashboard();
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }

  $effect(() => {
    void ui.dataVersion;
    untrack(load);
  });

  const hello = greeting(new Date().getHours());
  const today = $derived(data?.today ?? "");
  const isEmpty = $derived(
    !!data && !data.counts.active_clients && !data.counts.open_tasks && !data.cash && data.monthly.every((m) => !m.income && !m.expense),
  );
  const monthName = $derived(data ? monthLong(data.today.slice(0, 7)).split(" ")[0].toLowerCase() : "");

  async function settle(t: Transaction) {
    try {
      await api.finance.setSettled(t.id, true);
      toast(`${t.direction === "in" ? "Recebimento" : "Pagamento"} de ${formatBRL(t.amount_cents)} confirmado.`);
      ui.dataChanged();
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }

  async function charge(id: number) {
    try {
      await api.whatsapp.charge(id);
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }

  async function birthday(clientId: number) {
    try {
      await api.whatsapp.birthday(clientId);
    } catch (e) {
      toast(errorMessage(e), "error");
    }
  }

  function seeLate() {
    fin.clearFilters();
    fin.status = "Atrasado";
    fin.direction = "in";
    fin.period = { ...fin.period, scope: "tudo" };
    router.go("financeiro");
  }

  function seeDue() {
    fin.clearFilters();
    fin.status = "Previsto";
    fin.period = { ...fin.period, scope: "tudo" };
    router.go("financeiro");
  }

  const AGENDA_MAX = 7;
  const plural = (n: number, one: string, many: string) => `${n} ${n === 1 ? one : many}`;
</script>

<div class="page">
  <div class="page-head">
    <div>
      <h1>{hello}!</h1>
      <p class="muted">
        {#if data && !isEmpty}
          {#if data.counts.overdue_tasks || data.counts.today_tasks}
            {data.counts.today_tasks ? plural(data.counts.today_tasks, "tarefa para hoje", "tarefas para hoje") : "Nada para hoje"}{data.counts.overdue_tasks
              ? ` e ${plural(data.counts.overdue_tasks, "atrasada", "atrasadas")}`
              : ""}.
          {:else}
            Nenhum prazo para hoje em {ui.firmName}.
          {/if}
        {:else}
          Visão geral de {ui.firmName}.
        {/if}
      </p>
    </div>
    <button class="primary" onclick={() => (ui.quickTaskOpen = true)} aria-keyshortcuts="Control+Shift+T">
      <Icon name="plus" size={16} />Nova tarefa
    </button>
  </div>

  {#if data && isEmpty}
    <div class="card">
      <EmptyState icon="home" title="Bem-vindo ao LawCRM"
        text="Comece cadastrando seu primeiro cliente (Ctrl+N). Se quiser só explorar, carregue os dados de exemplo em Configurações."
        action="Cadastrar cliente" onaction={() => { router.go("clientes"); ui.requestNew("clientes"); }} />
      <p class="center">
        <button class="ghost linkish" onclick={() => router.go("configuracoes")}>Carregar dados de exemplo →</button>
        <button class="ghost linkish" onclick={() => router.go("configuracoes")}>Trazer dados de outro computador →</button>
      </p>
    </div>
  {:else if data}
    <div class="kpis">
      <button class="card kpi" onclick={() => router.go("tarefas")}>
        <span class="label">Tarefas para hoje</span>
        <span class="value">{data.counts.today_tasks}</span>
        <span class="sub">
          {#if data.counts.overdue_tasks}<span class="late"><Icon name="alert" size={13} />{plural(data.counts.overdue_tasks, "atrasada", "atrasadas")}</span>
          {:else}<span class="muted">nada atrasado</span>{/if}
        </span>
      </button>
      <button class="card kpi" onclick={() => router.go("processos")}>
        <span class="label">Processos ativos</span>
        <span class="value">{data.counts.active_cases}</span>
        <span class="sub muted">{plural(data.counts.active_clients, "cliente ativo", "clientes ativos")}</span>
      </button>
      <button class="card kpi" onclick={() => router.go("financeiro")}>
        <span class="label">Resultado de {monthName}</span>
        <span class="value">{formatBRL(data.month.balance)}</span>
        <span class="sub muted two">
          <span>Receitas {formatBRL(data.month.income)}</span>
          <span>Despesas {formatBRL(data.month.expense)}</span>
        </span>
      </button>
      <button class="card kpi" onclick={() => router.go("financeiro", "contas")}>
        <span class="label">Saldo em contas</span>
        <span class="value">{formatBRL(data.cash)}</span>
        <span class="sub">
          {#if data.overdue_receivable}<span class="late"><Icon name="alert" size={13} />{formatBRL(data.overdue_receivable)} a receber em atraso</span>
          {:else}<span class="muted">+ {formatBRL(data.month.income_pending)} a receber no mês</span>{/if}
        </span>
      </button>
    </div>

    <div class="cols">
      <div class="col">
        <section class="card panel">
          <header>
            <h2>Agenda <span class="muted small">atrasadas e próximos 7 dias</span></h2>
            <button class="ghost more" onclick={() => router.go("tarefas")}>Todas as tarefas →</button>
          </header>
          {#if data.agenda.length === 0}
            <p class="muted none">Nenhum prazo nos próximos 7 dias. 🎉</p>
          {:else}
            <ul class="tasks">
              {#each data.agenda.slice(0, AGENDA_MAX) as t (t.id)}
                <TaskItem task={t} {today} onedit={(x) => { taskEditing = x; taskOpen = true; }} />
              {/each}
            </ul>
            {#if data.agenda.length > AGENDA_MAX}
              <button class="ghost more extra" onclick={() => router.go("tarefas")}>
                + {data.agenda.length - AGENDA_MAX} na agenda — ver em Tarefas
              </button>
            {/if}
          {/if}
        </section>

        <section class="card panel">
          <header>
            <h2><Icon name="cake" size={16} /> Aniversariantes <span class="muted small">hoje e próximos 7 dias</span></h2>
          </header>
          {#if data.birthdays.length === 0}
            <p class="muted none">Nenhum aniversário nos próximos 7 dias. Cadastre a data de nascimento dos clientes para ver aqui.</p>
          {:else}
            <ul class="bdays">
              {#each data.birthdays as b (b.client_id)}
                <li class={{ now: b.days_left === 0 }}>
                  <a href={`#/clientes/${b.client_id}`}>
                    <span class="when">{formatDate(b.date).slice(0, 5)}<small>{b.days_left === 0 ? "hoje" : b.days_left === 1 ? "amanhã" : `em ${b.days_left} dias`}</small></span>
                    <span class="what"><span>{b.name}</span><small class="muted">{b.age} anos</small></span>
                  </a>
                  {#if b.phone}
                    <button class="ghost wa" onclick={() => birthday(b.client_id)} title="Mandar parabéns pelo WhatsApp"
                      aria-label={`Mandar parabéns para ${b.name} pelo WhatsApp`}><Icon name="chat" size={15} />{b.days_left === 0 ? " Parabéns" : ""}</button>
                  {/if}
                </li>
              {/each}
            </ul>
          {/if}
        </section>
      </div>

      <div class="col">
        <section class="card panel">
          <header>
            <h2>Vencimentos <span class="muted small">a receber e a pagar</span></h2>
            <button class="ghost more" onclick={seeDue}>Ver todos →</button>
          </header>
          {#if data.due.length === 0}
            <p class="muted none">Nenhum vencimento nos próximos 7 dias.</p>
          {:else}
            <ul class="due">
              {#each data.due as t (t.id)}
                <li class={{ overdue: isOverdue(t, today) }}>
                  <button class="body" onclick={() => { txEditing = t; txOpen = true; }}>
                    <span class="when">{formatDate(t.date).slice(0, 5)}<small>{relativeDays(t.date, today)}</small></span>
                    <span class="what">
                      <span>{t.description ?? t.category}</span>
                      <small class="muted">{t.client_name ?? t.category}</small>
                    </span>
                    <span class="amt">{formatBRL(signed(t))}</span>
                  </button>
                  <span class="acts">
                    {#if t.direction === "in" && t.client_id && isOverdue(t, today)}
                      <button class="ghost wa" onclick={() => charge(t.id)} aria-label={`Cobrar ${t.client_name} pelo WhatsApp`}
                        title="Cobrar pelo WhatsApp (mensagem pronta)"><Icon name="chat" size={15} /></button>
                    {/if}
                    <button class="ghost settle" onclick={() => settle(t)} aria-label={`Marcar como ${settledStatus(t.direction).toLowerCase()}`}
                      title={`Marcar como ${settledStatus(t.direction).toLowerCase()}`}><Icon name="check" size={15} /></button>
                  </span>
                </li>
              {/each}
            </ul>
            {#if data.overdue_receivable}
              <button class="ghost more late-link" onclick={seeLate}>Ver recebimentos em atraso →</button>
            {/if}
            {#if data.overdue_payable}
              <p class="late foot"><Icon name="alert" size={13} />{formatBRL(data.overdue_payable)} a pagar vencido</p>
            {/if}
          {/if}
        </section>

        <section class="card panel">
          <header><h2>Últimos andamentos</h2></header>
          {#if data.recent_events.length === 0}
            <p class="muted none">Os andamentos registrados nos processos aparecem aqui.</p>
          {:else}
            <ul class="events">
              {#each data.recent_events as e (e.id)}
                <li>
                  <a href={`#/processos/${e.case_id}`}>
                    <span class="meta muted">{formatDate(e.date)} · {e.kind}</span>
                    <span class="desc">{e.description}</span>
                    <span class="case muted">{e.client_name}{e.case_number ? ` · ${formatCaseNumber(e.case_number)}` : ""}</span>
                  </a>
                </li>
              {/each}
            </ul>
          {/if}
        </section>
      </div>
    </div>

    <section class="card panel chart">
      <header><h2>Receitas × despesas <span class="muted small">realizadas, últimos 12 meses</span></h2></header>
      <MonthlyChart data={data.monthly} />
    </section>
  {/if}
</div>

<TaskForm bind:open={taskOpen} task={taskEditing} />
<TransactionForm bind:open={txOpen} tx={txEditing} />

<style>
  .kpis { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 0.85rem; margin-bottom: 1rem; }
  .kpi { display: grid; gap: 0.15rem; text-align: left; align-content: start; justify-items: start; padding: 0.9rem 1rem; }
  .kpi:hover { border-color: var(--accent); background: var(--surface); }
  .label { font-size: 0.78rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.04em; font-weight: 500; }
  .value { font-size: 1.55rem; font-weight: 650; }
  .sub { font-size: 0.82rem; }
  .two { display: grid; }
  .late { color: var(--danger); font-weight: 600; display: inline-flex; gap: 0.3rem; align-items: center; }
  .small { font-size: 0.8rem; font-weight: 400; }
  .cols { display: grid; grid-template-columns: minmax(0, 1.45fr) minmax(0, 1fr); gap: 1rem; align-items: start; }
  .col { display: grid; grid-template-columns: minmax(0, 1fr); gap: 1rem; min-width: 0; }
  .panel { padding: 0.9rem 1rem; }
  .panel header { display: flex; align-items: baseline; justify-content: space-between; gap: 0.5rem; margin-bottom: 0.5rem; }
  .panel h2 { font-size: 1rem; display: flex; gap: 0.5rem; align-items: baseline; flex-wrap: wrap; }
  .more { font-size: 0.82rem; padding: 0.15rem 0.4rem; color: var(--accent); white-space: nowrap; }
  .none { margin: 0.4rem 0; font-size: 0.9rem; }
  ul { list-style: none; margin: 0; padding: 0; }
  .tasks { margin: 0 -1rem; border-top: 1px solid var(--border); }
  .due li { display: grid; grid-template-columns: 1fr auto; align-items: center; border-bottom: 1px solid var(--border); }
  .due li:last-child { border-bottom: none; }
  .due li.overdue { box-shadow: inset 3px 0 0 var(--danger); }
  .due .body { display: grid; grid-template-columns: 4.2rem minmax(0, 1fr) auto; gap: 0.6rem; align-items: center; border: none; background: none; padding: 0.5rem 0.25rem 0.5rem 0.5rem; text-align: left; font: inherit; color: inherit; border-radius: 0; }
  .due li:hover { background: var(--surface-2); }
  .when { display: grid; font-variant-numeric: tabular-nums; font-weight: 600; font-size: 0.9rem; }
  .when small { font-weight: 400; font-size: 0.75rem; color: var(--text-muted); }
  .overdue .when, .overdue .when small { color: var(--danger); }
  .what { display: grid; min-width: 0; font-size: 0.9rem; }
  .what > * { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .amt { font-variant-numeric: tabular-nums; font-weight: 600; font-size: 0.9rem; }
  .settle { padding: 0.3rem 0.45rem; color: var(--accent); margin-right: 0.2rem; }
  .acts { display: flex; align-items: center; }
  .wa { padding: 0.3rem 0.45rem; color: #128c7e; display: inline-flex; align-items: center; gap: 0.2rem; font-weight: 600; font-size: 0.82rem; }
  .late-link { color: var(--danger); margin-top: 0.4rem; }
  .bdays li { display: grid; grid-template-columns: minmax(0, 1fr) auto; align-items: center; border-bottom: 1px solid var(--border); }
  .bdays li:last-child { border-bottom: none; }
  .bdays li.now { box-shadow: inset 3px 0 0 var(--accent); }
  .bdays a { display: grid; grid-template-columns: 4.2rem minmax(0, 1fr); gap: 0.6rem; align-items: center; padding: 0.45rem 0.25rem 0.45rem 0.5rem; color: inherit; text-decoration: none; }
  .bdays a:hover .what span { color: var(--accent); }
  .bdays .now .when { color: var(--accent); }
  .foot { margin: 0.5rem 0 0; font-size: 0.82rem; }
  .events li + li { border-top: 1px solid var(--border); }
  .events a { display: grid; gap: 0.05rem; padding: 0.5rem 0.2rem; color: inherit; text-decoration: none; border-radius: 6px; }
  .events a:hover .desc { color: var(--accent); }
  .meta, .case { font-size: 0.78rem; }
  .desc { font-size: 0.92rem; }
  .chart { margin-top: 1rem; }
  .extra { margin-top: 0.4rem; }
  .center { text-align: center; margin: -0.5rem 0 1.2rem; }
  .linkish { color: var(--accent); }
  @media (max-width: 1100px) {
    .kpis { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    .cols { grid-template-columns: 1fr; }
  }
</style>
