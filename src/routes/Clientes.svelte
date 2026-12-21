<script lang="ts">
  import SectionScaffold from "../lib/components/SectionScaffold.svelte";
</script>

<SectionScaffold section="clientes" title="Clientes" subtitle="Pessoas físicas e jurídicas atendidas pelo escritório."
  primary="Novo cliente" icon="users" phase={2}
  emptyTitle="Nenhum cliente ainda"
  emptyText="Cadastre seu primeiro cliente para começar a vincular processos, tarefas e honorários." />
