<script lang="ts">
  import { api, inTauri } from "./lib/api";
  import CommandPalette from "./lib/components/CommandPalette.svelte";
  import ConfirmDialog from "./lib/components/ConfirmDialog.svelte";
  import Sidebar from "./lib/components/Sidebar.svelte";
  import SlideOver from "./lib/components/SlideOver.svelte";
  import Toasts from "./lib/components/Toasts.svelte";
  import TopBar from "./lib/components/TopBar.svelte";
  import { router } from "./lib/router.svelte";
  import { handleGlobalKeydown } from "./lib/shortcuts";
  import { applyAccent, ui } from "./lib/ui.svelte";
  import Clientes from "./routes/Clientes.svelte";
  import Configuracoes from "./routes/Configuracoes.svelte";
  import Dashboard from "./routes/Dashboard.svelte";
  import Financeiro from "./routes/Financeiro.svelte";
  import Processos from "./routes/Processos.svelte";
  import Tarefas from "./routes/Tarefas.svelte";

  const pages = { dashboard: Dashboard, clientes: Clientes, processos: Processos, tarefas: Tarefas, financeiro: Financeiro, configuracoes: Configuracoes };
  let Page = $derived(pages[router.section]);

  if (inTauri) {
    api.settings.get().then((s) => {
      if (s.firm_name) ui.firmName = s.firm_name;
      if (s.accent_color) applyAccent(s.accent_color);
    }).catch(() => {});
  }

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
<SlideOver bind:open={ui.quickTaskOpen} title="Nova tarefa rápida">
  <p class="muted">A criação rápida de tarefas (<kbd>Ctrl+Shift+T</kbd>) chega na Fase 4.</p>
  {#snippet footer()}
    <button onclick={() => (ui.quickTaskOpen = false)}>Fechar</button>
  {/snippet}
</SlideOver>
<ConfirmDialog />
<Toasts />

<style>
  .shell { display: flex; height: 100%; }
  .content { flex: 1; display: flex; flex-direction: column; min-width: 0; }
  main { flex: 1; overflow: auto; }
  main:focus { outline: none; }
</style>
