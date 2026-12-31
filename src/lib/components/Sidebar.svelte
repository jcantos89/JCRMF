<script lang="ts">
  import { router, SECTIONS } from "../router.svelte";
  import { ui } from "../ui.svelte";
  import Icon from "./Icon.svelte";
</script>

<nav class="sidebar" aria-label="Navegação principal">
  <div class="brand" title={ui.firmName}>
    {#if ui.logo}
      <img class="custom" src={ui.logo} alt="" />
    {:else}
      <span class="logo" aria-hidden="true"><Icon name="scale" size={18} /></span>
    {/if}
    <span class="name">{ui.firmName}</span>
  </div>
  <ul>
    {#each SECTIONS as s (s.id)}
      <li>
        <a href={`#/${s.id}`} class={{ active: router.section === s.id }}
          aria-current={router.section === s.id ? "page" : undefined}>
          <Icon name={s.icon} />
          <span>{s.label}</span>
          {#if s.id === "andamentos" && ui.pubUnread > 0}
            <b class="count" title="Publicações não lidas">{ui.pubUnread > 99 ? "99+" : ui.pubUnread}</b>
          {/if}
          <kbd aria-hidden="true">Alt+{s.key}</kbd>
        </a>
      </li>
    {/each}
  </ul>
</nav>

<style>
  .sidebar {
    /* largura fixa: sem flex:none a barra encolhia em telas com conteúdo largo (Financeiro)
       e o destaque do item ativo vazava para a área de trabalho */
    width: var(--sidebar-w);
    flex: none;
    overflow: hidden;
    background: var(--surface);
    border-right: 1px solid var(--border);
    display: flex;
    flex-direction: column;
    padding: 0.75rem 0.6rem;
    gap: 0.75rem;
  }
  .brand { display: flex; align-items: center; gap: 0.6rem; padding: 0.3rem 0.5rem 0.6rem; font-weight: 650; }
  .custom { width: 30px; height: 30px; object-fit: contain; border-radius: 6px; flex: none; }
  .brand .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .logo {
    display: grid; place-items: center; flex: none;
    width: 30px; height: 30px; border-radius: 8px;
    background: var(--accent); color: var(--accent-fg);
  }
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 2px; }
  a {
    display: flex; align-items: center; gap: 0.65rem;
    padding: 0.5rem 0.6rem; border-radius: var(--radius);
    color: var(--text); text-decoration: none; font-weight: 500;
  }
  li { min-width: 0; }
  a span { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  a :global(svg), a kbd, .count { flex: none; }
  .count {
    background: var(--accent); color: var(--accent-fg); border-radius: 999px;
    font-size: 0.72rem; padding: 0 0.42rem; line-height: 1.35rem; min-width: 1.35rem; text-align: center;
  }
  /* o atalho só ocupa espaço ao passar o mouse/focar: invisível (opacity 0), ele alargava o item
     além da barra e o destaque do ativo invadia a área de trabalho */
  a kbd { display: none; }
  a:hover { background: var(--surface-2); }
  a:hover kbd, a:focus-visible kbd { display: inline-block; margin-block: -0.25rem; }
  a.active { background: color-mix(in srgb, var(--accent) 14%, transparent); color: var(--accent); }
</style>
