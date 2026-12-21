<script lang="ts">
  import { router } from "../lib/router.svelte";
  import ProcessoDetalhe from "./ProcessoDetalhe.svelte";
  import ProcessosLista from "./ProcessosLista.svelte";

  let id = $derived(router.param && /^\d+$/.test(router.param) ? Number(router.param) : null);
</script>

{#if id !== null}
  <ProcessoDetalhe {id} />
{:else}
  <ProcessosLista />
{/if}
