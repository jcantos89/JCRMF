<script lang="ts">
  import { router } from "../lib/router.svelte";
  import ClienteDetalhe from "./ClienteDetalhe.svelte";
  import ClientesLista from "./ClientesLista.svelte";

  let id = $derived(router.param && /^\d+$/.test(router.param) ? Number(router.param) : null);
</script>

{#if id !== null}
  <ClienteDetalhe {id} />
{:else}
  <ClientesLista />
{/if}
