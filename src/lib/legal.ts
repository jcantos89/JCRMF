// Taxonomia jurídica — espelha `src-tauri/src/domain/legal.rs` (o backend valida).
export const AREAS = [
  "Cível", "Trabalhista", "Criminal", "Tributário", "Família", "Previdenciário", "Empresarial", "Consumidor",
] as const;
export type Area = (typeof AREAS)[number];

export const CASE_STATUSES = ["Ativo", "Suspenso", "Encerrado", "Arquivado"] as const;
export type CaseStatus = (typeof CASE_STATUSES)[number];
export const isClosedStatus = (s: string) => s === "Encerrado" || s === "Arquivado";

export const EVENT_KINDS = [
  "Distribuição", "Despacho", "Decisão", "Sentença", "Audiência", "Petição", "Publicação", "Recurso", "Acordo", "Outro",
] as const;
