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

/** Soma `k` meses a uma data ISO; o dia é limitado ao fim do mês (31/01 + 1 → 28/02 ou 29/02). */
export function addMonths(iso: string, k: number): string {
  const y = Number(iso.slice(0, 4));
  const m = Number(iso.slice(5, 7));
  const d = Number(iso.slice(8, 10));
  const idx = y * 12 + (m - 1) + k;
  const ny = Math.floor(idx / 12);
  const nm = (idx % 12) + 1;
  return `${ny}-${pad(nm)}-${pad(Math.min(d, lastDay(ny, nm)))}`;
}

/** Vencimentos mensais a partir do primeiro, sempre no mesmo dia do mês (quando existe). */
export function monthlyDueDates(first: string, n: number): string[] {
  return Array.from({ length: Math.max(0, n) }, (_, i) => addMonths(first, i));
}

/** Divide o total em `n` parcelas iguais; os centavos que sobram vão para a última (igual ao núcleo). */
export function splitInstallments(total: number, n: number): number[] {
  if (!(n > 0) || !(total > 0)) return [];
  const base = Math.floor(total / n);
  const v = Array<number>(n).fill(base);
  v[n - 1] += total - base * n;
  return v;
}

/** Alíquotas somadas aos honorários do contrato (pontos-base: 1% = 100). */
export const IBS_CBS_BP = 735;
export const INSS_BP = 1100;
/** Juros simples do parcelamento: 1% ao mês. */
export const INSTALLMENT_INTEREST_BP = 100;

export interface ContractPrice {
  fee: number;
  ibs_cbs: number;
  inss: number;
  base: number;
  interest: number;
  total: number;
}

const bpOf = (cents: number, bp: number) => Math.floor((cents * bp + 5000) / 10000);

/** Mesmo cálculo do núcleo: tributos sobre os honorários, somados; juros simples pelo prazo. */
export function contractPrice(fee: number, ibsCbs: boolean, inss: boolean, n: number, interestBp: number): ContractPrice {
  const t1 = ibsCbs ? bpOf(fee, IBS_CBS_BP) : 0;
  const t2 = inss ? bpOf(fee, INSS_BP) : 0;
  const base = fee + t1 + t2;
  const interest = n > 1 ? bpOf(base, interestBp * n) : 0;
  return { fee, ibs_cbs: t1, inss: t2, base, interest, total: base + interest };
}

/** "Parcela 2/5", "À vista" ou null para lançamentos avulsos. */
export function installmentLabel(t: { contract_id: number | null; installment_no: number | null; installments: number | null }): string | null {
  if (t.contract_id == null) return null;
  if (!t.installments || t.installments <= 1) return "À vista";
  return `Parcela ${t.installment_no}/${t.installments}`;
}
