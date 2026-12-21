<script lang="ts">
  import SectionScaffold from "../lib/components/SectionScaffold.svelte";
</script>

<SectionScaffold section="tarefas" title="Tarefas" subtitle="Prazos e pendências da equipe."
  primary="Nova tarefa" icon="check" phase={4}
  emptyTitle="Tudo em dia por aqui"
  emptyText="Crie tarefas de qualquer tela com Ctrl+Shift+T. Prazos de hoje e atrasados aparecem em destaque." />
