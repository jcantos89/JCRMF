<script lang="ts">
  // Selo de status com cor semântica fixa (não depende da cor de destaque).
  let { label, tone }: { label: string; tone?: "green" | "amber" | "gray" | "blue" | "red" | "slate" } = $props();
  const auto: Record<string, "green" | "amber" | "gray" | "blue" | "red" | "slate"> = {
    Ativo: "green", Suspenso: "amber", Encerrado: "slate", Arquivado: "gray",
    Pendente: "blue", "Em andamento": "amber", "Concluída": "green",
    Baixa: "gray", "Média": "blue", Alta: "amber", Urgente: "red",
    Previsto: "blue", Pago: "slate", Recebido: "green",
    PF: "slate", PJ: "slate",
  };
  let t = $derived(tone ?? auto[label] ?? "gray");
</script>

<span class="badge {t}">{label}</span>

<style>
  .badge {
    display: inline-block; padding: 0.08rem 0.5rem; border-radius: 999px;
    font-size: 0.78rem; font-weight: 600; white-space: nowrap; border: 1px solid transparent;
  }
  .green { background: #e3f5e9; color: #146c2e; }
  .amber { background: #fdf0d9; color: #8a4b00; }
  .blue { background: #e2ecfd; color: #1747a6; }
  .red { background: #fde4e4; color: #a51d1d; }
  .slate { background: #e8ebf0; color: #3a4352; }
  .gray { background: transparent; color: var(--text-muted); border-color: var(--border); }
  @media (prefers-color-scheme: dark) {
    .green { background: #163a24; color: #7ee2a2; }
    .amber { background: #3d2c10; color: #f6c26b; }
    .blue { background: #172a4d; color: #9cc0ff; }
    .red { background: #4a1717; color: #ff9d9d; }
    .slate { background: #2a303a; color: #c4ccd8; }
  }
</style>
