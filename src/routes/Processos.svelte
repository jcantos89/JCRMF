<script lang="ts">
  import SectionScaffold from "../lib/components/SectionScaffold.svelte";
</script>

<SectionScaffold section="processos" title="Processos" subtitle="Acompanhe processos, andamentos e prazos."
  primary="Novo processo" icon="scale" phase={3}
  emptyTitle="Nenhum processo cadastrado"
  emptyText="Cadastre um processo com o número CNJ e acompanhe os andamentos em uma linha do tempo." />
