// Utilitários do gráfico (puros, testáveis).
import { MONTHS } from "./finance";

/** Escala "redonda": topo e passos de 1/2/2,5/5 × 10^n que cobrem `max` em ~`count` intervalos. */
export function niceScale(max: number, count = 4): { top: number; step: number; ticks: number[] } {
  if (!(max > 0)) return { top: 1, step: 1, ticks: [0, 1] };
  const raw = max / count;
  const mag = 10 ** Math.floor(Math.log10(raw));
  const step = [1, 2, 2.5, 5, 10].map((m) => m * mag).find((s) => s >= raw) ?? 10 * mag;
  const top = Math.ceil(max / step) * step;
  const ticks: number[] = [];
  for (let v = 0; v <= top + step / 2; v += step) ticks.push(Math.round(v));
  return { top, step, ticks };
}

const nf1 = new Intl.NumberFormat("pt-BR", { maximumFractionDigits: 1 });

/** Valor compacto em reais a partir de centavos: "R$ 850", "R$ 12 mil", "R$ 1,2 mi". */
export function compactBRL(cents: number): string {
  const r = cents / 100;
  const a = Math.abs(r);
  const sign = r < 0 ? "-" : "";
  if (a >= 1_000_000) return `${sign}R$ ${nf1.format(a / 1_000_000)} mi`;
  if (a >= 1_000) return `${sign}R$ ${nf1.format(a / 1_000)} mil`;
  return `${sign}R$ ${Math.round(a)}`;
}

/** "2026-03" → "mar" (ou "mar/26" com o ano). */
export function monthShort(ym: string, withYear = false): string {
  const m = MONTHS[Number(ym.slice(5, 7)) - 1]?.slice(0, 3) ?? ym;
  return withYear ? `${m}/${ym.slice(2, 4)}` : m;
}

/** "2026-03" → "Março de 2026". */
export function monthLong(ym: string): string {
  const m = MONTHS[Number(ym.slice(5, 7)) - 1] ?? "";
  return `${m.charAt(0).toUpperCase()}${m.slice(1)} de ${ym.slice(0, 4)}`;
}

/** Saudação conforme a hora local. */
export function greeting(hour: number): string {
  if (hour < 5) return "Boa noite";
  if (hour < 12) return "Bom dia";
  if (hour < 18) return "Boa tarde";
  return "Boa noite";
}
