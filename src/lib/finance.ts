// Regras de apresentação do Financeiro (puras, testáveis).
import type { Direction } from "./api";

export const MONTHS = [
  "janeiro", "fevereiro", "março", "abril", "maio", "junho",
  "julho", "agosto", "setembro", "outubro", "novembro", "dezembro",
] as const;

export const PAYMENT_METHODS = ["PIX", "Transferência", "Boleto", "Cartão", "Dinheiro", "Cheque", "Outro"] as const;

export type Scope = "mes" | "ano" | "tudo";

export interface Period {
  scope: Scope;
  year: number;
  month: number; // 1..12
}

const pad = (n: number) => String(n).padStart(2, "0");

/** Último dia do mês (month 1..12). */
export function lastDay(year: number, month: number): number {
  return new Date(Date.UTC(year, month, 0)).getUTCDate();
}

/** Intervalo ISO [from, to] do período; "tudo" não restringe. */
export function periodRange(p: Period): { date_from: string | null; date_to: string | null } {
  if (p.scope === "tudo") return { date_from: null, date_to: null };
  if (p.scope === "ano") return { date_from: `${p.year}-01-01`, date_to: `${p.year}-12-31` };
  return { date_from: `${p.year}-${pad(p.month)}-01`, date_to: `${p.year}-${pad(p.month)}-${pad(lastDay(p.year, p.month))}` };
}

export function periodLabel(p: Period): string {
  if (p.scope === "tudo") return "Todo o período";
  if (p.scope === "ano") return String(p.year);
  const m = MONTHS[p.month - 1];
  return `${m.charAt(0).toUpperCase()}${m.slice(1)} de ${p.year}`;
}

/** Avança/recua o período (mês a mês ou ano a ano). */
export function shiftPeriod(p: Period, delta: number): Period {
  if (p.scope === "ano") return { ...p, year: p.year + delta };
  if (p.scope === "tudo") return p;
  const idx = p.year * 12 + (p.month - 1) + delta;
  return { ...p, year: Math.floor(idx / 12), month: (idx % 12) + 1 };
}

export function currentPeriod(today: string, scope: Scope = "mes"): Period {
  return { scope, year: Number(today.slice(0, 4)), month: Number(today.slice(5, 7)) };
}

/** Status "realizado" conforme a direção. */
export const settledStatus = (d: Direction) => (d === "in" ? "Recebido" : "Pago");

export function isSettled(status: string): boolean {
  return status === "Recebido" || status === "Pago";
}

/** Previsto com data passada: está em atraso. */
export function isOverdue(t: { status: string; date: string }, today: string): boolean {
  return !isSettled(t.status) && t.date < today;
}

/** Valor com sinal para exibição: receitas positivas, despesas negativas. */
export function signed(t: { direction: Direction; amount_cents: number }): number {
  return t.direction === "in" ? t.amount_cents : -t.amount_cents;
}
