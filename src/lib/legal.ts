// Taxonomia jurídica — espelha `src-tauri/src/domain/legal.rs` (o backend valida).
export const AREAS = [
  "Cível", "Trabalhista", "Criminal", "Tributário", "Família", "Previdenciário", "Empresarial", "Consumidor",
  "Ambiental", "Fazenda Pública", "JEC", "JEFAZ", "Administrativo",
] as const;

/** Rótulo por extenso para siglas (o valor gravado continua sendo a sigla). */
export const AREA_LABELS: Record<string, string> = {
  JEC: "JEC — Juizado Especial Cível",
  JEFAZ: "JEFAZ — Juizado Especial da Fazenda Pública",
};
export const areaLabel = (a: string) => AREA_LABELS[a] ?? a;

export const CASE_KINDS = ["Judicial", "Extrajudicial"] as const;

/** Estado civil: chave gravada → [masculino, feminino]. Espelha domain/qualification.rs. */
export const MARITAL: [string, string, string][] = [
  ["solteiro", "solteiro", "solteira"],
  ["casado", "casado", "casada"],
  ["divorciado", "divorciado", "divorciada"],
  ["viuvo", "viúvo", "viúva"],
  ["separado", "separado judicialmente", "separada judicialmente"],
  ["uniao_estavel", "em união estável", "em união estável"],
];
export function maritalLabel(key: string | null | undefined, sex?: string | null): string {
  const m = MARITAL.find(([k]) => k === key);
  if (!m) return "";
  if (sex === "F") return m[2];
  if (sex === "M") return m[1];
  return m[1] === m[2] ? m[1] : `${m[1]}/${m[2]}`;
}

/** Nacionalidades sugeridas (gravadas no masculino; o app flexiona na qualificação). */
export const NATIONALITIES = [
  "brasileiro", "português", "argentino", "uruguaio", "paraguaio", "boliviano", "chileno", "peruano",
  "colombiano", "venezuelano", "italiano", "espanhol", "alemão", "francês", "japonês", "chinês",
  "norte-americano", "haitiano", "angolano",
];
export type Area = (typeof AREAS)[number];

export const CASE_STATUSES = ["Ativo", "Suspenso", "Encerrado", "Arquivado"] as const;
export type CaseStatus = (typeof CASE_STATUSES)[number];
export const isClosedStatus = (s: string) => s === "Encerrado" || s === "Arquivado";

export const EVENT_KINDS = [
  "Distribuição", "Despacho", "Decisão", "Sentença", "Audiência", "Petição", "Publicação", "Recurso", "Acordo", "Outro",
] as const;

/** Flexiona a nacionalidade (gravada no masculino), como em domain/qualification.rs. */
export function nationalityLabel(nat: string, sex?: string | null): string {
  const n = nat.trim().toLowerCase();
  if (sex !== "F") return n;
  if (n.endsWith("ês")) return n.slice(0, -2) + "esa";
  if (n.endsWith("ão")) return n.slice(0, -2) + "ã";
  if (n.endsWith("o")) return n.slice(0, -1) + "a";
  if (n.endsWith("ol")) return n + "a";
  return n;
}
