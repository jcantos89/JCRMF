<script lang="ts">
  import { listen } from "@tauri-apps/api/event";
  import { api, errorMessage, inTauri, type CollectionMessage, type ReminderMessage, type SyncResult, type Task, type Transaction } from "./lib/api";
  import CommandPalette from "./lib/components/CommandPalette.svelte";
  import ConfirmDialog from "./lib/components/ConfirmDialog.svelte";
  import Sidebar from "./lib/components/Sidebar.svelte";
  import TaskForm from "./lib/components/TaskForm.svelte";
  import TransactionForm from "./lib/components/TransactionForm.svelte";
  import Toasts from "./lib/components/Toasts.svelte";
  import TopBar from "./lib/components/TopBar.svelte";
  import { router } from "./lib/router.svelte";
  import { handleGlobalKeydown } from "./lib/shortcuts";
  import { applyAccent, takeFlash, ui } from "./lib/ui.svelte";
  import { toast } from "./lib/toast.svelte";
  import Andamentos from "./routes/Andamentos.svelte";
  import Clientes from "./routes/Clientes.svelte";
  import Configuracoes from "./routes/Configuracoes.svelte";
  import Dashboard from "./routes/Dashboard.svelte";
  import Financeiro from "./routes/Financeiro.svelte";
  import Processos from "./routes/Processos.svelte";
  import Tarefas from "./routes/Tarefas.svelte";

  const pages = { dashboard: Dashboard, clientes: Clientes, processos: Processos, tarefas: Tarefas, financeiro: Financeiro, andamentos: Andamentos, configuracoes: Configuracoes };
  let Page = $derived(pages[router.section]);

  if (inTauri) {
    api.settings.get().then((s) => {
      if (s.firm_name) ui.firmName = s.firm_name;
      if (s.accent_color) applyAccent(s.accent_color);
      ui.logo = s.firm_logo ?? null;
    }).catch(() => {});
    const flash = takeFlash();
    if (flash) toast(flash, "success", 6000);

    // Lembretes: o núcleo mostra a notificação do sistema; aqui, um aviso dentro do app também.
    listen<ReminderMessage>("reminder", (e) => {
      toast(`${e.payload.title} — ${e.payload.body.replace("\n", " · ")}`, "info", 12000);
      ui.dataChanged();
    });
    // Clique na notificação: abre a tarefa.
    listen<number>("open-task", async (e) => {
      try {
        openTask = await api.tasks.get(e.payload);
        openTaskOpen = true;
      } catch (err) {
        toast(errorMessage(err), "error");
      }
    });
    // Aviso de cobrança (recebível que vence amanhã); o clique na notificação abre o lançamento.
    listen<CollectionMessage>("collection", (e) => {
      toast(`${e.payload.title} — ${e.payload.body.replace("\n", " · ")}`, "info", 12000);
    });
    // Andamentos: contador de não lidas e aviso da busca automática do dia no DJEN.
    api.publications.status().then((s) => (ui.pubUnread = s.unread)).catch(() => {});
    listen<SyncResult>("publications-synced", (e) => {
      api.publications.status().then((s) => (ui.pubUnread = s.unread)).catch(() => {});
      const n = e.payload.new;
      if (n > 0 && router.section !== "andamentos") {
        toast(`${n} publicaç${n > 1 ? "ões novas" : "ão nova"} no DJEN — veja em Andamentos (Alt+6).`, "info", 10000);
      }
    });
    // Aniversário (às 9h): aviso dentro do app; o clique na notificação abre o cadastro.
    listen<{ name: string; age: number }>("birthday", (e) => {
      toast(`Hoje é aniversário de ${e.payload.name} (${e.payload.age} anos) — mande os parabéns pelo WhatsApp no Dashboard.`, "info", 12000);
    });
    listen<number>("open-client", (e) => router.go("clientes", e.payload));
    listen<number>("open-transaction", async (e) => {
      try {
        openTx = await api.finance.get(e.payload);
        openTxOpen = true;
      } catch (err) {
        toast(errorMessage(err), "error");
      }
    });
  }

  let openTx = $state<Transaction | null>(null);
  let openTxOpen = $state(false);

  let openTask = $state<Task | null>(null);
  let openTaskOpen = $state(false);

  let main = $state<HTMLElement>();
  // Ao trocar de seção, rola para o topo e move o foco para o conteúdo (leitores de tela).
  $effect(() => {
    void router.section;
    main?.scrollTo(0, 0);
  });
</script>

<svelte:window onkeydown={handleGlobalKeydown} />

<div class="shell">
  <Sidebar />
  <div class="content">
    <TopBar />
    <main bind:this={main} tabindex="-1">
      <Page />
    </main>
  </div>
</div>

<CommandPalette />
<TaskForm bind:open={ui.quickTaskOpen} preset={ui.taskContext} />
<TaskForm bind:open={openTaskOpen} task={openTask} />
<TransactionForm bind:open={openTxOpen} tx={openTx} />
<ConfirmDialog />
<Toasts />

<style>
  .shell { display: flex; height: 100%; }
  .content { flex: 1; display: flex; flex-direction: column; min-width: 0; }
  main { flex: 1; overflow: auto; }
  main:focus { outline: none; }
</style>
