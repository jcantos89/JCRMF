// Municípios do IBGE por UF, embutidos no app (funciona offline). O JSON (~85 KB) só é
// carregado na primeira vez que alguém escolhe uma UF.
let cache: Record<string, string[]> | null = null;

export async function municipios(uf: string): Promise<string[]> {
  if (!uf) return [];
  cache ??= (await import("./municipios.json")).default as Record<string, string[]>;
  return cache[uf] ?? [];
}

/** Compara sem acento e sem caixa ("sao paulo" = "São Paulo"). */
export function sameCity(a: string, b: string): boolean {
  const k = (s: string) => s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").trim().toLowerCase();
  return k(a) === k(b);
}
