<script lang="ts">
  import SectionScaffold from "../lib/components/SectionScaffold.svelte";
</script>

<SectionScaffold section="financeiro" title="Financeiro" subtitle="Contas, lançamentos, honorários e resultado por cliente e processo."
  primary="Novo lançamento" icon="wallet" phase={5}
  emptyTitle="Nenhum lançamento ainda"
  emptyText="Registre receitas e despesas. A conta “Caixa” e as categorias básicas já estão criadas." />
