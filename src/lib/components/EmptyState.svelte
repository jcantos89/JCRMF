<script lang="ts">
  import Icon from "./Icon.svelte";
  let {
    icon,
    title,
    text,
    action,
    onaction,
  }: { icon: string; title: string; text: string; action?: string; onaction?: () => void } = $props();
</script>

<div class="empty">
  <div class="ico"><Icon name={icon} size={28} /></div>
  <h2>{title}</h2>
  <p class="muted">{text}</p>
  {#if action && onaction}
    <button class="primary" onclick={onaction}><Icon name="plus" size={16} />{action}</button>
  {/if}
</div>

<style>
  .empty { display: grid; justify-items: center; text-align: center; gap: 0.6rem; padding: 3.5rem 1rem; }
  .ico { display: grid; place-items: center; width: 60px; height: 60px; border-radius: 50%; background: var(--surface-2); color: var(--accent); }
  p { max-width: 420px; margin: 0 0 0.5rem; }
</style>
