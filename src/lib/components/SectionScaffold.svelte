<script lang="ts">
  // Esqueleto de seção usado na Fase 1: título, ação primária única,
  // estado vazio e painel lateral. As fases seguintes substituem o conteúdo.
  import type { Section } from "../router.svelte";
  import { ui } from "../ui.svelte";
  import EmptyState from "./EmptyState.svelte";
  import Icon from "./Icon.svelte";
  import SlideOver from "./SlideOver.svelte";

  let {
    section,
    title,
    subtitle,
    primary,
    icon,
    emptyTitle,
    emptyText,
    phase,
  }: {
    section: Section;
    title: string;
    subtitle: string;
    primary: string;
    icon: string;
    emptyTitle: string;
    emptyText: string;
    phase: number;
  } = $props();

  let panelOpen = $state(false);
  let lastSeen = 0;

  // Ctrl+N / paleta → abre o painel desta seção.
  $effect(() => {
    const r = ui.newRequest;
    if (r && r.section === section && r.n !== lastSeen) {
      lastSeen = r.n;
      panelOpen = true;
    }
  });
</script>

<div class="page">
  <div class="page-head">
    <div>
      <h1>{title}</h1>
      <p class="muted">{subtitle}</p>
    </div>
    <button class="primary" onclick={() => (panelOpen = true)} aria-keyshortcuts="Control+N">
      <Icon name="plus" size={16} />{primary}
    </button>
  </div>

  <div class="card">
    <EmptyState {icon} title={emptyTitle} text={emptyText} action={primary} onaction={() => (panelOpen = true)} />
  </div>
</div>

<SlideOver bind:open={panelOpen} title={primary}>
  <p class="muted">O formulário de <strong>{primary.toLowerCase()}</strong> chega na Fase {phase}.</p>
  <p class="muted">Este painel já funciona como nas próximas telas: <kbd>Esc</kbd> fecha, o foco fica preso aqui dentro e volta para onde estava.</p>
  {#snippet footer()}
    <button onclick={() => (panelOpen = false)}>Fechar</button>
  {/snippet}
</SlideOver>
