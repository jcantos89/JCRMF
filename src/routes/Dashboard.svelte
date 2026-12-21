<script lang="ts">
  import { formatBRL } from "../lib/format";
  import { router } from "../lib/router.svelte";
  import { ui } from "../lib/ui.svelte";
  import Icon from "../lib/components/Icon.svelte";

  const cards = [
    { title: "Tarefas de hoje", value: "0", icon: "check", go: "tarefas" as const },
    { title: "Processos ativos", value: "0", icon: "scale", go: "processos" as const },
    { title: "Saldo do mês", value: formatBRL(0), icon: "wallet", go: "financeiro" as const },
    { title: "Próximos vencimentos", value: "0", icon: "alert", go: "financeiro" as const },
  ];
</script>

<div class="page">
  <div class="page-head">
    <div>
      <h1>Olá! 👋</h1>
      <p class="muted">Visão geral de {ui.firmName}.</p>
    </div>
    <button class="primary" onclick={() => (ui.quickTaskOpen = true)} aria-keyshortcuts="Control+Shift+T">
      <Icon name="plus" size={16} />Nova tarefa
    </button>
  </div>

  <div class="grid">
    {#each cards as c (c.title)}
      <button class="card stat" onclick={() => router.go(c.go)}>
        <span class="ico"><Icon name={c.icon} /></span>
        <span class="label muted">{c.title}</span>
        <span class="value">{c.value}</span>
      </button>
    {/each}
  </div>

  <section class="card activity">
    <h2>Atividade recente</h2>
    <p class="muted">Nada por aqui ainda. Comece cadastrando um cliente — pressione <kbd>Ctrl+N</kbd>.</p>
  </section>
</div>

<style>
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(220px, 1fr)); gap: 1rem; margin-bottom: 1rem; }
  .stat { display: grid; grid-template-columns: auto 1fr; grid-template-rows: auto auto; gap: 0.2rem 0.75rem; text-align: left; align-items: center; padding: 1rem 1.1rem; }
  .stat:hover { border-color: var(--accent); background: var(--surface); }
  .ico { grid-row: span 2; display: grid; place-items: center; width: 40px; height: 40px; border-radius: 10px; background: color-mix(in srgb, var(--accent) 14%, transparent); color: var(--accent); }
  .label { font-size: 0.88rem; }
  .value { font-size: 1.45rem; font-weight: 650; font-variant-numeric: tabular-nums; }
  .activity h2 { margin-bottom: 0.4rem; }
  .activity p { margin: 0; }
</style>
